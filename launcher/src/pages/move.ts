import { listen } from '@tauri-apps/api/event'
import { invoke, isTauri } from '@tauri-apps/api/core'
import { icons } from '../controls'
import { t } from '../i18n'
import { refreshSettings } from '../persistence'
import { el, formatBytes, replaceContent, tx } from '../render'
import { state } from '../state'
import { esc } from '../ui'
import { views } from '../views'

export type MoveItem = 'saves' | 'settings' | 'mods' | 'shaders' | 'gameData' | 'runtimes'

export interface FoundItem {
  item: MoveItem
  bytes: number
  defaultOn: boolean
}

export interface FoundVodka {
  base: string
  items: FoundItem[]
}

export interface MoveOutcome {
  item: MoveItem
  copied: number
  skipped: number
  error: string | null
}

export interface MoveProgress {
  item: MoveItem
  done: number
  total: number
}

let found: FoundVodka | null | undefined
let dismissed = false
let done = false
let open = false
let busy = false
let selected = new Set<MoveItem>()
let progress: MoveProgress | null = null
let outcomes: MoveOutcome[] | null = null
let fatalError: string | null = null
let listenerReady = false

function itemLabel(item: MoveItem): string {
  switch (item) {
    case 'saves': return t('Saves')
    case 'settings': return t('Settings')
    case 'mods': return t('Mods')
    case 'shaders': return t('Shaders')
    case 'gameData': return t('Game data')
    case 'runtimes': return t('Runtimes')
  }
}

export function setMoveStateForTest(next: {
  found?: FoundVodka | null
  dismissed?: boolean
  done?: boolean
  open?: boolean
  busy?: boolean
  outcomes?: MoveOutcome[] | null
  fatalError?: string | null
}): void {
  if ('found' in next) {
    found = next.found
    selected = new Set((found?.items ?? []).filter(i => i.defaultOn).map(i => i.item))
  }
  if (next.dismissed !== undefined) dismissed = next.dismissed
  if (next.done !== undefined) done = next.done
  if (next.open !== undefined) open = next.open
  if (next.busy !== undefined) busy = next.busy
  if ('outcomes' in next) outcomes = next.outcomes ?? null
  if ('fatalError' in next) fatalError = next.fatalError ?? null
}

export function hasVodkaFound(): boolean {
  return !!found && found.items.length > 0
}

export async function refreshVodkaFound(): Promise<void> {
  if (!isTauri()) return
  try {
    const next = await invoke<FoundVodka | null>('find_vodka')
    found = next
    if (next) {
      selected = new Set(next.items.filter(i => i.defaultOn).map(i => i.item))
    }
    updateMoveSlot()
  } catch {
    found = null
  }
}

export function updateMoveSlot(): void {
  const slot = el('home-extra')
  if (slot) {
    const html = renderMoveCard()
    if (slot.innerHTML !== html) replaceContent(slot, html)
  }
}

function ensureProgressListener(): void {
  if (listenerReady || !isTauri()) return
  listenerReady = true
  void listen<MoveProgress>('vodka-move-progress', event => {
    progress = event.payload
    updateMoveSlot()
  })
}

export function renderMoveCard(): string {
  if (!found || found.items.length === 0) return ''
  if (!open && (done || dismissed)) return ''

  let body = ''
  if (busy) {
    const label = progress ? itemLabel(progress.item) : t('Copying…')
    const pct = progress && progress.total > 0
      ? Math.min(100, Math.round((progress.done / progress.total) * 100))
      : null
    body = `
      <div class="move-progress">
        <div class="move-progress-head">
          <span>${esc(label)}</span>
          <span>${pct != null ? `${pct}%` : '…'}</span>
        </div>
        <div class="progress-track${pct == null ? ' indeterminate' : ''}" role="progressbar"${pct != null ? ` aria-valuenow="${pct}"` : ''}>
          <div class="progress-fill" style="width:${pct != null ? pct : 34}%"></div>
        </div>
      </div>
      <div class="move-actions">
        <button type="button" class="btn sm" id="vodka-move-cancel" data-action="vodka-move-cancel">${tx('Cancel')}</button>
      </div>`
  } else if (outcomes) {
    const failed = outcomes.filter(o => o.error)
    const rows = outcomes.map(o => `
      <li class="move-outcome ${o.error ? 'is-bad' : 'is-ok'}">
        <span>${o.error ? icons.warn : icons.check}</span>
        <strong>${esc(itemLabel(o.item))}</strong>
        <span>${esc(o.error ?? t('{0} copied', o.copied))}</span>
      </li>`).join('')
    body = `
      <ul class="move-outcomes">${rows}</ul>
      <div class="move-actions">
        ${failed.length ? `<button type="button" class="btn sm primary" id="vodka-move-retry" data-action="vodka-move-retry">${tx('Try again')}</button>` : ''}
        <button type="button" class="btn sm ghost" id="vodka-move-dismiss" data-action="vodka-move-dismiss">${tx(failed.length ? 'Dismiss' : 'Done')}</button>
      </div>`
  } else if (fatalError) {
    body = `
      <p class="bad" role="alert">${esc(fatalError)}</p>
      <div class="move-actions">
        <button type="button" class="btn sm primary" id="vodka-move-retry" data-action="vodka-move-retry">${tx('Try again')}</button>
        <button type="button" class="btn sm ghost" id="vodka-move-dismiss" data-action="vodka-move-dismiss">${tx('Dismiss')}</button>
      </div>`
  } else {
    const list = found.items.map(item => `
      <label class="move-item">
        <input type="checkbox" data-move-item="${item.item}"${selected.has(item.item) ? ' checked' : ''}>
        <span class="move-item-name">${esc(itemLabel(item.item))}</span>
        <span class="move-item-size"><bdi>${esc(formatBytes(item.bytes))}</bdi></span>
      </label>`).join('')
    body = `
      <div class="move-list">${list}</div>
      <div class="move-actions">
        <button type="button" class="btn sm primary" id="vodka-move-start" data-action="vodka-move-start"${selected.size === 0 ? ' disabled' : ''}>${tx('Copy selected')}</button>
        <button type="button" class="btn sm ghost" id="vodka-move-dismiss" data-action="vodka-move-dismiss">${tx('Dismiss')}</button>
      </div>`
  }

  return `<section class="home-card move-card" id="vodka-move-card" aria-labelledby="vodka-move-title">
    <div class="home-card-head">
      <h2 id="vodka-move-title">${tx('Move from VODKA')}</h2>
    </div>
    <p class="home-card-summary">${tx('VODKA keeps working. Cal only copies.')} ${tx('Some shaders may still need preparing.')}</p>
    ${body}
  </section>`
}

export function toggleMoveItem(item: MoveItem, checked: boolean): void {
  if (checked) selected.add(item)
  else selected.delete(item)
  const start = el<HTMLButtonElement>('vodka-move-start')
  if (start) start.disabled = busy || selected.size === 0
}

export async function runMoveAction(
  action: string,
  selectTab?: (tab: string) => void,
  onCopied?: (items: MoveItem[]) => Promise<void> | void,
): Promise<void> {
  if (action === 'vodka-move-open') {
    open = true
    outcomes = null
    fatalError = null
    if (found === undefined) await refreshVodkaFound()
    if (state.tab !== 'Play' && selectTab) selectTab('Play')
    else updateMoveSlot()
    return
  }
  if (action === 'vodka-move-dismiss') {
    dismissed = true
    open = false
    updateMoveSlot()
    return
  }
  if (action === 'vodka-move-cancel') {
    if (isTauri()) await invoke('cancel_vodka_move')
    return
  }
  if (action === 'vodka-move-start' || action === 'vodka-move-retry') {
    if (busy || selected.size === 0) return
    ensureProgressListener()
    busy = true
    outcomes = null
    fatalError = null
    progress = null
    updateMoveSlot()
    try {
      const items = [...selected]
      const res = await invoke<MoveOutcome[]>('move_from_vodka', { items })
      outcomes = res
      const anyFailed = res.some(o => !!o.error)
      if (!anyFailed) {
        done = true
        open = false
      }
      if (res.some(o => !o.error && o.item === 'settings')) {
        await refreshSettings()
      }
      await onCopied?.(res.filter(o => !o.error).map(o => o.item))
    } catch (error) {
      fatalError = String(error)
    } finally {
      busy = false
      progress = null
      updateMoveSlot()
      views.updateChrome()
    }
  }
}
