// Vollständig fiktive Beispiele. Die Demo öffnet keine Arbeitskopien.
function demoData() {
  const sources = [
    ['atlas-web', 'main', 2, 3, ['M src/App.tsx', 'M styles/theme.css', 'U docs/shortcuts.md']],
    ['billing-api', 'main', 0, 0],
    ['cloud-sync', 'feature/retry', 1, null, ['M src/retry.rs'], 1],
    ['data-pipeline', 'develop', -2, -2],
    ['design-system', 'main', 0, 5],
    ['docs-portal', 'main', 0, 0, ['M README.md', 'D guide/intro.md']],
    ['export-service', 'fix/timeouts', 0, null, ['C src/queue.py', 'C src/jobs.py']],
    ['field-notes', 'main', 0, 0, [], 2],
    ['image-tools', 'main', 0, 1],
    ['mobile-app', 'develop', 3, null, ['U src/Login.swift', 'U src/Profile.swift']],
    ['notification-hub', 'main', 0, 0],
    ['orbit-cli', 'main', 0, 2],
    ['photo-library', 'main', 0, null, [], 1],
    ['release-tools', 'main', 0, 0],
    ['search-index', 'main', 0, 'error'],
    ['server-config', 'main', 0, null],
    ['studio-kit', 'main', 0, 'diverged'],
    ['telemetry', 'main', -1, null],
    ['widget-lab', 'main', 0, 0, ['M src/Chart.tsx']],
    ['workbench', 'main', 0, 0],
  ];
  const sampleDiffs = [
    ['@@ -12,4 +12,5 @@', ' export function App() {', '-  const theme = "light";',
      '+  const theme = useTheme();', '+  useShortcuts();', '   return <Workspace theme={theme} />;', ' }'],
    ['@@ -1,3 +1,4 @@', ' :root {', '-  --accent: #888;', '+  --accent: #435ae7;', '+  --border: #e1e4eb;', ' }'],
    ['@@ -0,0 +1,3 @@', '+# Keyboard shortcuts', '+', '+Press Ctrl+K to find an action.'],
  ];
  function remote(value, isPublic) {
    return {
      name: isPublic ? 'github' : 'origin', public: isPublic, sync: !isPublic,
      error: value === 'error', equal: value === 0, different: value !== 0,
      ahead: value === 'diverged' ? 2 : Math.max(0, +value || 0),
      behind: value === 'diverged' ? 1 : Math.max(0, -value || 0),
    };
  }
  const repos = sources.map(([name, branch, sync, gh, paths = [], stashes = 0], i) => {
    const files = paths.map(p => [p[0], p.slice(2)]);
    const count = code => files.filter(f => f[0] === code).length;
    const oid = (0x4ab79d1 + i * 0x11a2b3).toString(16);
    const remotes = [remote(sync, false)];
    if (gh !== null) remotes.push(remote(gh, true));
    return {
      name, branch, oid, files, stashes, remotes, modules: 0,
      modified: count('M'), deleted: count('D'), untracked: count('U'), conflicts: count('C'),
      access: gh === 'error', publish: gh > 0 || gh === 'diverged',
      review: Boolean(files.length || stashes || sync || gh),
      branches: [[branch, oid, '', ''], ...(i === 0 ? [
        ['feature/search', 'd4a20b8', '', 'covered'], ['fix/sidebar', '7b91cef', '', 'uncovered'],
      ] : [])],
      diffs: i === 0 ? sampleDiffs : [],
    };
  });
  repos[0].commits = [
    ['4ab79d1', 'Add keyboard shortcuts'],
    ['d4a20b8', 'Improve search results'],
    ['fe02c87', 'Update navigation icons'],
  ];
  return {root: 'projekte', repos, demo: true};
}
