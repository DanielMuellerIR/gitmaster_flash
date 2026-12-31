//! Native, zugängliche Fensterknöpfe im selben Streifen wie der WebView.
use std::{cell::Cell, ptr::null_mut, rc::Rc, sync::mpsc};
use tauri::{LogicalSize, WebviewWindow};
use windows_sys::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        Graphics::{
            Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute},
            Gdi::{
                BeginPaint, ClientToScreen, CombineRgn, CreatePen, CreateRectRgn, CreateSolidBrush,
                DeleteObject, DrawFocusRect, EndPaint, FillRect, GetStockObject, HDC, HOLLOW_BRUSH,
                InvalidateRect, LineTo, MoveToEx, PAINTSTRUCT, PS_SOLID, RGN_DIFF, Rectangle,
                SelectObject, SetWindowRgn,
            },
        },
        UI::{
            HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi},
            Input::KeyboardAndMouse::{
                GetFocus, ReleaseCapture, SetCapture, TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT,
                TrackMouseEvent,
            },
            Shell::{DefSubclassProc, GetWindowSubclass, RemoveWindowSubclass, SetWindowSubclass},
            WindowsAndMessaging::{
                BM_GETSTATE, BN_CLICKED, BS_PUSHBUTTON, BST_PUSHED, CreateWindowExW, DestroyWindow,
                GetClientRect, GetParent, GetWindowRect, HTBOTTOMRIGHT, HTCLOSE, HTLEFT,
                HTMAXBUTTON, HTMINBUTTON, HTTRANSPARENT, HWND_TOP, IsIconic, IsZoomed,
                PostMessageW, SC_CLOSE, SC_MAXIMIZE, SC_MINIMIZE, SC_RESTORE, SM_CYCAPTION,
                SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
                SWP_SHOWWINDOW, SendMessageW, SetWindowPos, SetWindowTextW, WM_CAPTURECHANGED,
                WM_COMMAND, WM_LBUTTONUP, WM_MOUSEMOVE, WM_NCCALCSIZE, WM_NCDESTROY, WM_NCHITTEST,
                WM_NCLBUTTONDBLCLK, WM_NCLBUTTONDOWN, WM_NCMOUSELEAVE, WM_NCMOUSEMOVE, WM_PAINT,
                WM_PRINTCLIENT, WM_SYSCOMMAND, WM_WINDOWPOSCHANGED, WS_CHILD, WS_TABSTOP,
            },
        },
    },
    w,
};

const SUBCLASS: usize = 1;
const HIT_CODES: [u32; 3] = [HTMINBUTTON, HTMAXBUTTON, HTCLOSE];
const BUTTON_ID: usize = 0x5020;

struct Frame {
    webview: HWND,
    buttons: [HWND; 3],
    hovered: Cell<Option<usize>>,
    pressed: Cell<Option<usize>>,
    colors: Cell<[u32; 3]>,
    german: Cell<bool>,
    last_layout: Cell<Option<(i32, i32, i32, bool)>>,
}

pub(super) fn install(window: &WebviewWindow) -> bool {
    let Ok(parent) = window.hwnd() else {
        return false;
    };
    let (send, receive) = mpsc::channel();
    let result = window.with_webview(move |webview| {
        let mut container = Default::default();
        if unsafe { webview.controller().ParentWindow(&mut container) }.is_ok() {
            let _ = send.send(container.0 as usize);
        }
    });
    // In setup führt Tauri with_webview direkt auf dem Hauptthread aus. Ohne
    // Container bleibt der Standardrahmen aktiv, bevor wir das HWND ändern.
    let Ok(container) = receive.try_recv() else {
        return false;
    };
    let container = container as HWND;
    let installed = result.is_ok()
        && !container.is_null()
        && container != parent.0
        && unsafe { attach(parent.0, container) };
    if installed {
        // Microsoft empfiehlt höchstens 500 effektive Pixel für Snap-Layouts.
        let _ = window.set_min_size(Some(LogicalSize::new(500, 480)));
    }
    installed
}

unsafe fn attach(parent: HWND, webview: HWND) -> bool {
    unsafe {
        if frame_for(parent).is_some() {
            return true;
        }
        let buttons = std::array::from_fn(|index| {
            CreateWindowExW(
                0,
                w!("BUTTON"),
                w!(""),
                WS_CHILD | WS_TABSTOP | BS_PUSHBUTTON as u32,
                0,
                0,
                0,
                0,
                parent,
                (BUTTON_ID + index) as _,
                null_mut(),
                std::ptr::null(),
            )
        });
        let frame = Rc::new(Frame {
            webview,
            buttons,
            hovered: Cell::new(None),
            pressed: Cell::new(None),
            colors: Cell::new([0x00fbfeff, 0x00484d51, 0x00e3eaef]),
            german: Cell::new(false),
            last_layout: Cell::new(None),
        });
        // Die echten Buttons bleiben als Steuerelemente für UI Automation
        // erreichbar. Die Maus fällt an das Hauptfenster durch, damit der
        // Windows-Shell das Nichtclient-Hitresultat HTMAXBUTTON vorliegt.
        if buttons.iter().all(|&button| {
            !button.is_null() && SetWindowSubclass(button, Some(button_proc), SUBCLASS, 0) != 0
        }) {
            let data = Rc::into_raw(Rc::clone(&frame));
            if SetWindowSubclass(parent, Some(frame_proc), SUBCLASS, data as usize) != 0 {
                if SetWindowPos(
                    parent,
                    null_mut(),
                    0,
                    0,
                    0,
                    0,
                    SWP_FRAMECHANGED | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
                ) != 0
                    && frame_for(parent).is_some()
                    && layout(parent, &frame)
                {
                    return true;
                }
                SetWindowRgn(webview, null_mut(), 1);
                if RemoveWindowSubclass(parent, Some(frame_proc), SUBCLASS) != 0 {
                    drop(Rc::from_raw(data));
                }
            } else {
                drop(Rc::from_raw(data));
            }
        }
        for button in buttons.into_iter().filter(|button| !button.is_null()) {
            let _ = DestroyWindow(button);
        }
        false
    }
}

unsafe fn frame_for(window: HWND) -> Option<Rc<Frame>> {
    let mut data = 0;
    unsafe {
        if GetWindowSubclass(window, Some(frame_proc), SUBCLASS, &mut data) == 0 {
            return None;
        }
        let pointer = data as *const Frame;
        Rc::increment_strong_count(pointer);
        Some(Rc::from_raw(pointer))
    }
}

unsafe extern "system" fn button_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    unsafe {
        if message == WM_NCHITTEST {
            return HTTRANSPARENT as LRESULT;
        }
        if matches!(message, WM_PAINT | WM_PRINTCLIENT) {
            let parent = GetParent(window);
            if let Some(frame) = frame_for(parent)
                && let Some(index) = frame.buttons.iter().position(|&button| button == window)
            {
                let mut paint = PAINTSTRUCT::default();
                let dc = if message == WM_PAINT {
                    BeginPaint(window, &mut paint)
                } else {
                    wparam as HDC
                };
                draw_button(parent, &frame, index, dc);
                if message == WM_PAINT {
                    EndPaint(window, &paint);
                }
                return 0;
            }
        }
        if message == WM_NCDESTROY {
            RemoveWindowSubclass(window, Some(button_proc), SUBCLASS);
        }
        DefSubclassProc(window, message, wparam, lparam)
    }
}

unsafe fn labels(window: HWND, frame: &Frame) {
    unsafe {
        let maximized = IsZoomed(window) != 0;
        let names = match (frame.german.get(), maximized) {
            (true, true) => [w!("Minimieren"), w!("Wiederherstellen"), w!("Schließen")],
            (true, false) => [w!("Minimieren"), w!("Maximieren"), w!("Schließen")],
            (false, true) => [w!("Minimize"), w!("Restore"), w!("Close")],
            (false, false) => [w!("Minimize"), w!("Maximize"), w!("Close")],
        };
        for (button, name) in frame.buttons.into_iter().zip(names) {
            SetWindowTextW(button, name);
        }
    }
}

unsafe fn layout(window: HWND, frame: &Frame) -> bool {
    unsafe {
        let mut area = RECT::default();
        if IsIconic(window) != 0 || GetClientRect(window, &mut area) == 0 {
            return false;
        }
        let dpi = GetDpiForWindow(window) as i32;
        let current = (area.right, area.bottom, dpi, IsZoomed(window) != 0);
        if frame.last_layout.get() == Some(current) {
            return true;
        }
        update_state(frame, &frame.hovered, None);
        let button_width = 46 * dpi / 96;
        let button_height = (47 * dpi / 96).min(area.bottom);
        let left = (area.right - 3 * button_width).max(0);
        let view = CreateRectRgn(0, 0, area.right, area.bottom);
        let caption = CreateRectRgn(left, 0, area.right, button_height);
        let valid =
            !view.is_null() && !caption.is_null() && CombineRgn(view, view, caption, RGN_DIFF) != 0;
        DeleteObject(caption);
        if !valid || SetWindowRgn(frame.webview, view, 1) == 0 {
            DeleteObject(view);
            frame.last_layout.set(None);
            return false;
        }
        for (index, button) in frame.buttons.into_iter().enumerate() {
            if SetWindowPos(
                button,
                HWND_TOP,
                left + index as i32 * button_width,
                0,
                button_width,
                button_height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            ) == 0
            {
                frame.last_layout.set(None);
                return false;
            }
        }
        frame.last_layout.set(Some(current));
        labels(window, frame);
        true
    }
}

unsafe fn button_at(frame: &Frame, point: POINT) -> Option<usize> {
    frame.buttons.iter().position(|&button| unsafe {
        let mut rect = RECT::default();
        GetWindowRect(button, &mut rect) != 0
            && (rect.left..rect.right).contains(&point.x)
            && (rect.top..rect.bottom).contains(&point.y)
    })
}

fn message_point(lparam: LPARAM) -> POINT {
    POINT {
        x: lparam as i16 as i32,
        y: (lparam >> 16) as i16 as i32,
    }
}

unsafe fn client_button(window: HWND, frame: &Frame, lparam: LPARAM) -> Option<usize> {
    let mut point = message_point(lparam);
    unsafe {
        (ClientToScreen(window, &mut point) != 0)
            .then(|| button_at(frame, point))
            .flatten()
    }
}

unsafe fn draw_button(window: HWND, frame: &Frame, index: usize, dc: HDC) {
    unsafe {
        let button = frame.buttons[index];
        let mut area = RECT::default();
        if dc.is_null() || GetClientRect(button, &mut area) == 0 {
            return;
        }
        let [background, foreground, hover] = frame.colors.get();
        let pushed = SendMessageW(button, BM_GETSTATE, 0, 0) as u32 & BST_PUSHED != 0;
        let highlighted = frame.hovered.get() == Some(index) || pushed;
        let close_hover = index == 2 && highlighted;
        let fill = if close_hover {
            0x00262ac5
        } else if highlighted {
            hover
        } else {
            background
        };
        let brush = CreateSolidBrush(fill);
        FillRect(dc, &area, brush);
        DeleteObject(brush);

        let dpi = GetDpiForWindow(window) as i32;
        let scale = |size| (size * dpi + 48) / 96;
        let pen = CreatePen(
            PS_SOLID,
            scale(1).max(1),
            if close_hover { 0x00ffffff } else { foreground },
        );
        let old_pen = SelectObject(dc, pen);
        let old_brush = SelectObject(dc, GetStockObject(HOLLOW_BRUSH));
        let x = (area.left + area.right) / 2;
        let y = (area.top + area.bottom) / 2;
        let r = scale(5);
        match index {
            0 => line(dc, x - r, y, x + r + 1, y),
            1 if IsZoomed(window) == 0 => {
                Rectangle(dc, x - r, y - r, x + r + 1, y + r + 1);
            }
            1 => {
                let offset = scale(2);
                Rectangle(dc, x - r, y - r + offset, x + r - offset + 1, y + r + 1);
                MoveToEx(dc, x - r + offset, y - r + offset, null_mut());
                LineTo(dc, x - r + offset, y - r);
                LineTo(dc, x + r, y - r);
                LineTo(dc, x + r, y + r - offset);
                LineTo(dc, x + r - offset, y + r - offset);
            }
            _ => {
                line(dc, x - r, y - r, x + r + 1, y + r + 1);
                line(dc, x - r, y + r, x + r + 1, y - r - 1);
            }
        }
        SelectObject(dc, old_brush);
        SelectObject(dc, old_pen);
        DeleteObject(pen);
        if GetFocus() == button {
            DrawFocusRect(dc, &area);
        }
    }
}

unsafe fn line(dc: HDC, x0: i32, y0: i32, x1: i32, y1: i32) {
    unsafe {
        MoveToEx(dc, x0, y0, null_mut());
        LineTo(dc, x1, y1);
    }
}

unsafe fn command(window: HWND, index: usize) {
    unsafe {
        let command = match index {
            0 => SC_MINIMIZE,
            1 if IsZoomed(window) == 0 => SC_MAXIMIZE,
            1 => SC_RESTORE,
            _ => SC_CLOSE,
        };
        PostMessageW(window, WM_SYSCOMMAND, command as WPARAM, 0);
    }
}

unsafe fn update_state(frame: &Frame, state: &Cell<Option<usize>>, index: Option<usize>) {
    let previous = state.replace(index);
    if previous != index {
        for button in [previous, index].into_iter().flatten() {
            unsafe { InvalidateRect(frame.buttons[button], std::ptr::null(), 0) };
        }
    }
}

pub(super) fn set_theme(window: &WebviewWindow, dark: bool, colors: [u32; 3], german: bool) {
    if let Ok(hwnd) = window.hwnd() {
        let handle = hwnd.0 as usize;
        let _ =
            window.run_on_main_thread(move || unsafe {
                let window = handle as HWND;
                let Some(frame) = frame_for(window) else {
                    return;
                };
                frame.colors.set(colors.map(|rgb| {
                    ((rgb & 0x0000ff) << 16) | (rgb & 0x00ff00) | ((rgb & 0xff0000) >> 16)
                }));
                frame.german.set(german);
                labels(window, &frame);
                for button in frame.buttons {
                    InvalidateRect(button, std::ptr::null(), 0);
                }
                let dark = u32::from(dark);
                DwmSetWindowAttribute(
                    window,
                    DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                    (&dark as *const u32).cast(),
                    size_of::<u32>() as u32,
                );
            });
    }
}

unsafe extern "system" fn frame_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    data: usize,
) -> LRESULT {
    unsafe {
        // Win32 kann während eines synchronen Aufrufs erneut in die
        // Fensterprozedur eintreten und die Subclass entfernen.
        let data = data as *const Frame;
        Rc::increment_strong_count(data);
        let frame = Rc::from_raw(data);
        let caption_button = || HIT_CODES.iter().position(|&hit| hit as WPARAM == wparam);
        match message {
            WM_NCCALCSIZE => {
                // Windows berechnet weiterhin die äußeren Resize-Ränder und
                // den Arbeitsbereich maximierter Fenster. Nur der Platz für
                // das alte Titelband wird dem Client zugeschlagen.
                DefSubclassProc(window, message, wparam, lparam);
                (*(lparam as *mut RECT)).top -=
                    GetSystemMetricsForDpi(SM_CYCAPTION, GetDpiForWindow(window));
                return 0;
            }
            WM_NCHITTEST => {
                let standard = DefSubclassProc(window, message, wparam, lparam);
                if (HTLEFT as LRESULT..=HTBOTTOMRIGHT as LRESULT).contains(&standard) {
                    return standard;
                }
                return button_at(&frame, message_point(lparam))
                    .map_or(standard, |index| HIT_CODES[index] as LRESULT);
            }
            WM_NCMOUSEMOVE => {
                let button = caption_button();
                if button.is_some() && button != frame.hovered.get() {
                    TrackMouseEvent(&mut TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_NONCLIENT | TME_LEAVE,
                        hwndTrack: window,
                        dwHoverTime: 0,
                    });
                }
                update_state(&frame, &frame.hovered, button);
            }
            WM_NCMOUSELEAVE => update_state(&frame, &frame.hovered, None),
            WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK => {
                if let Some(index) = caption_button() {
                    update_state(&frame, &frame.pressed, Some(index));
                    update_state(&frame, &frame.hovered, Some(index));
                    SetCapture(window);
                    return 0;
                }
            }
            WM_MOUSEMOVE if frame.pressed.get().is_some() => {
                update_state(
                    &frame,
                    &frame.hovered,
                    client_button(window, &frame, lparam),
                );
                return 0;
            }
            WM_LBUTTONUP if frame.pressed.get().is_some() => {
                let pressed = frame.pressed.get();
                let hovered = client_button(window, &frame, lparam);
                update_state(&frame, &frame.hovered, hovered);
                update_state(&frame, &frame.pressed, None);
                ReleaseCapture();
                if hovered == pressed
                    && let Some(index) = hovered
                {
                    command(window, index);
                }
                return 0;
            }
            WM_CAPTURECHANGED => {
                update_state(&frame, &frame.pressed, None);
                update_state(&frame, &frame.hovered, None);
            }
            WM_COMMAND if (wparam >> 16) == BN_CLICKED as usize => {
                if let Some(index) = frame
                    .buttons
                    .iter()
                    .position(|&button| button == lparam as HWND)
                {
                    command(window, index);
                    return 0;
                }
            }
            WM_WINDOWPOSCHANGED => {
                let result = DefSubclassProc(window, message, wparam, lparam);
                // Wry hat den Container jetzt auf die neue Client-Größe gezogen.
                if let Some(frame) = frame_for(window) {
                    layout(window, &frame);
                }
                return result;
            }
            WM_NCDESTROY => {
                if RemoveWindowSubclass(window, Some(frame_proc), SUBCLASS) != 0 {
                    drop(Rc::from_raw(data));
                }
            }
            _ => {}
        }
        DefSubclassProc(window, message, wparam, lparam)
    }
}
