import assert from 'node:assert/strict'
import test from 'node:test'
import { runInNewContext } from 'node:vm'
import ts from 'typescript'
import { launcherScript, statements } from './launcher-source.mjs'

const moveNames = ['itemLabel', 'setMoveStateForTest', 'hasVodkaFound', 'updateMoveSlot', 'renderMoveCard', 'toggleMoveItem']
const moveFns = statements.filter(node => ts.isFunctionDeclaration(node) && moveNames.includes(node.name?.text))
const moveVars = statements.filter(node => ts.isVariableStatement(node) &&
  ['found', 'dismissed', 'done', 'open', 'busy', 'selected', 'progress', 'outcomes', 'fatalError', 'listenerReady'].includes(
    node.declarationList.declarations[0].name.getText(),
  ))
const script = launcherScript([...moveVars, ...moveFns].map(node => node.getText().replace(/^export /, '')).join('\n'))

function fixture() {
  const elements = {
    'home-extra': { innerHTML: '' },
    'vodka-move-start': { disabled: false },
  }
  const state = {
    elements,
    el: id => elements[id],
    esc: String,
    tx: (k, ...a) => k.replace(/\{(\d+)\}/g, (_, i) => a[i]),
    t: (k, ...a) => k.replace(/\{(\d+)\}/g, (_, i) => a[i]),
    formatBytes: bytes => `${bytes} B`,
    icons: { check: 'ok', warn: 'warn' },
    replaceContent(target, html) { target.innerHTML = html },
  }
  runInNewContext(script, state)
  return state
}

test('Move card appears only when VODKA is found and neither done nor dismissed', () => {
  const s = fixture()
  s.setMoveStateForTest({ found: null, done: false, dismissed: false, open: false })
  assert.equal(s.renderMoveCard(), '')

  s.setMoveStateForTest({
    found: {
      base: 'C:\\Users\\x\\AppData\\Roaming\\app.skuza.vodka',
      items: [
        { item: 'shaders', bytes: 2048, defaultOn: true },
        { item: 'gameData', bytes: 4096, defaultOn: false },
      ],
    },
    done: false,
    dismissed: false,
    open: false,
  })
  const html = s.renderMoveCard()
  assert.match(html, /VODKA keeps working\. Cal only copies\./)
  assert.match(html, /Some shaders may still need preparing\./)
  assert.match(html, /2048 B/)
  assert.match(html, /4096 B/)
  assert.match(html, /data-move-item="shaders" checked/)
  assert.doesNotMatch(html, /data-move-item="gameData" checked/)

  s.setMoveStateForTest({ dismissed: true })
  assert.equal(s.renderMoveCard(), '')

  s.setMoveStateForTest({ dismissed: false, done: true })
  assert.equal(s.renderMoveCard(), '')

  s.setMoveStateForTest({ open: true })
  assert.match(s.renderMoveCard(), /id="vodka-move-card"/)
})

test('Unticking all items disables the copy button, and failures offer Try again', () => {
  const s = fixture()
  s.setMoveStateForTest({
    found: {
      base: 'C:\\vodka',
      items: [{ item: 'shaders', bytes: 1024, defaultOn: true }],
    },
    done: false,
    dismissed: false,
    open: false,
  })
  s.toggleMoveItem('shaders', false)
  assert.equal(s.elements['vodka-move-start'].disabled, true)

  s.setMoveStateForTest({
    outcomes: [{ item: 'shaders', copied: 0, skipped: 0, error: 'Disk full' }],
  })
  const html = s.renderMoveCard()
  assert.match(html, /Shaders/)
  assert.match(html, /Disk full/)
  assert.match(html, /id="vodka-move-retry"/)
})
