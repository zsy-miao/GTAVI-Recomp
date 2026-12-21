import assert from 'node:assert/strict'
import { registerHooks } from 'node:module'
import test from 'node:test'
import { runInNewContext } from 'node:vm'
import ts from 'typescript'
import { launcherScript, statements } from './launcher-source.mjs'

registerHooks({
  resolve(specifier, context, next) {
    return next(specifier.startsWith('.') && !specifier.endsWith('.ts') ? specifier + '.ts' : specifier, context)
  },
})
const { state: initialState } = await import('../src/state.ts')

const homeFns = [
  'enabledModsCount', 'hasGameProblem', 'homeSceneSvg', 'renderGameProblem',
  'renderPcCard', 'renderSetupCard', 'homeSubtitle', 'renderHome', 'updateHome',
  'updateActionbar',
  'selectTab', 'normalizeTab', 'primaryTab', 'renderPane',
]
const parts = statements.filter(node => ts.isFunctionDeclaration(node) && homeFns.includes(node.name?.text))
const registry = statements.find(node => ts.isVariableStatement(node) &&
  node.declarationList.declarations[0].name.getText() === 'pages')
const tabs = statements.filter(node => ts.isVariableStatement(node) &&
  ['primary', 'subTabs'].includes(node.declarationList.declarations[0].name.getText()))
const script = launcherScript([registry, ...tabs, ...parts].map(node => node.getText().replace(/^export /, '')).join('\n'))

function fixture(overrides = {}) {
  const footerGroup = { hidden: false }
  const elements = {
    'topbar-launch': { classList: { toggle() {} }, closest: () => footerGroup },
    'launch-more': { classList: { toggle() {} } },
    'home-launch': { classList: { toggle() {} } },
    'home-launch-more': { classList: { toggle() {} } },
    'launch-now': {},
    'prepare-play': {},
    'shader-progress': {},
    'play-after-label': {},
    'play-after': {},
    'canvas': { dataset: {}, scrollTop: 0, classList: { toggle() {} } },
    'pane': { setAttribute() {}, innerHTML: '' },
    'section-tabs': { dataset: {}, innerHTML: '', querySelectorAll: () => [] },
    'launch-menu': { hidePopover() {} },
  }
  const state = {
    tab: 'Play',
    subTab: '',
    focusAfterStart: false,
    ready: true,
    firstRunPending: false,
    pathStates: {
      gameDir: { state: 'ok', detail: 'Ready' },
      larpExe: { state: 'ok', detail: 'Ready' },
      dataDir: { state: 'ok', detail: 'Ready' },
      cacheDir: { state: 'ok', detail: 'Ready' },
      bindings: { state: 'optional', detail: 'Optional' },
      shaderReplace: { state: 'optional', detail: 'Auto' },
      modsDir: { state: 'optional', detail: 'Optional' },
    },
    setupChecks: [],
    config: { paths: { gameDir: 'C:\\Games\\GTA6' }, launch: {} },
    hardware: { gpu: 'NVIDIA GeForce RTX 4060', vramBytes: 8 * 1024 ** 3 },
    mods: { mods: [{ enabled: true }, { enabled: false }], vise: null },
    process: null,
    telemetry: { startedAt: null },
    document: { activeElement: null },
    footerGroup,
    elements,
    el: id => elements[id],
    esc: String,
    tx: (k, ...a) => k.replace(/\{(\d+)\}/g, (_, i) => a[i]),
    t: (k, ...a) => k.replace(/\{(\d+)\}/g, (_, i) => a[i]),
    icons: { play: 'play', stop: 'stop', chevron: 'chev', warn: 'warn', folder: 'folder', settings: 'settings' },
    playPage: { render: () => state.renderHome(), update: () => state.updateHome() },
    settingsPage: { render: () => 'settings' },
    modsPage: { render: () => 'mods' },
    savesPage: { render: () => 'saves' },
    systemPage: { render: () => 'system' },
    logsPage: { render: () => 'logs' },
    playHeading: () => ['Ready to play', 'RTX 4060 · 8 GiB VRAM'],
    graphicsSummary: () => 'Series S, DLSS Quality, 1920×1080',
    compactGpuName: name => name,
    formatBytes: bytes => `${Math.round(bytes / 1024 ** 3)} GiB`,
    shadersReady: () => false,
    showFirstRun: () => !state.ready || state.firstRunPending,
    firstRunReady: () => state.ready,
    firstRunPlayHint: () => 'Finish setup to play',
    isPlaying: () => !!state.process?.active && state.process.kind === 'play',
    pathsReady: () => true,
    playWhenDone: () => false,
    updateTopbarLiveChip() {},
    updateShaderDrawer() {},
    updateChrome() {},
    sectionTabs: () => '',
    replaceContent(target, html) { target.innerHTML = html },
    refreshSettings() {},
    refreshPcChecks: async () => {},
    updateSystemBadge() {},
    refreshRuntimes() {},
    refreshSaveSources() {},
    refreshMods() {},
    renderMoveCard: () => '',
    updateMoveSlot() {},
    setNotice() {},
    benchmarkPage: () => ({ mount() {} }),
    ...overrides,
  }
  runInNewContext(script, state)
  return state
}

test('Cal opens on Home, and choosing Home after setup stays on Home', () => {
  assert.equal(initialState.tab, 'Play')

  const s = fixture({ tab: 'Settings', firstRunPending: false, ready: true })
  s.selectTab('Play')
  assert.equal(s.tab, 'Play')
  assert.match(s.elements.pane.innerHTML, /id="home-extra"/)
  assert.match(s.elements.pane.innerHTML, /id="home-launch"/)
})

test('Home hides footer launch buttons and keeps Home and footer buttons in sync', () => {
  const s = fixture({ tab: 'Play', firstRunPending: false, ready: true })
  s.updateActionbar()
  assert.equal(s.footerGroup.hidden, true)
  assert.equal(s.elements['home-launch'].disabled, false)
  assert.match(s.elements['home-launch'].innerHTML, /Play/)

  s.process = { active: true, kind: 'play' }
  s.updateActionbar()
  assert.equal(s.elements['home-launch'].disabled, false)
  assert.equal(s.elements['topbar-launch'].disabled, false)
  assert.match(s.elements['home-launch'].innerHTML, /Stop game/)
  assert.match(s.elements['topbar-launch'].innerHTML, /Stop game/)

  s.tab = 'Settings'
  s.updateActionbar()
  assert.equal(s.footerGroup.hidden, false)
})

test('Home shows a game folder problem with a button opening the setting', () => {
  const s = fixture({
    pathStates: {
      gameDir: { state: 'missing', detail: 'Not set' },
    },
  })
  const html = s.renderHome()
  assert.match(html, /id="home-game-problem"/)
  assert.match(html, /data-jump-settings="launcher" data-focus-path="gameDir"/)
})
