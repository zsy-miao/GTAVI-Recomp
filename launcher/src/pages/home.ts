import { defaultUpscalerMode, icons, outputSize } from '../controls'
import { activeConsoleProfile } from '../graphics-presets'
import { listSeparator, t } from '../i18n'
import { playWhenDone, shadersReady } from '../preparation'
import {
  compactGpuName,
  displayChoice,
  el,
  formatBytes,
  formatChoiceLabel,
  isNvidiaGpu,
  replaceContent,
  settingValue,
  tx,
} from '../render'
import { state } from '../state'
import { esc } from '../ui'
import { type Page } from '../views'
import { firstRunPlayHint, firstRunReady, firstRunSubtitle, showFirstRun } from './first-run'
import { renderMoveCard, updateMoveSlot } from './move'
import { consoleField } from './settings/presets'

export function isPlaying(): boolean {
  return !!state.process?.active && state.process.kind === 'play'
}

export function playHeading(): [string, string] {
  if (isPlaying()) return [t('Playing'), t('Changes here apply the next time you start the game. Press F10 in game to change settings now.')]
  if (showFirstRun()) return [t('Set up VODKA'), firstRunSubtitle()]
  if (state.process?.active && state.process.kind === 'shaders') {
    return [t('Preparing shaders'), playWhenDone()
      ? t('The game starts when preparation finishes.')
      : t('You can change settings while shaders are prepared.')]
  }
  if (state.process?.crash) {
    return [t('The game closed unexpectedly'), '']
  }
  const warning = firstRunReady() && state.setupChecks.some(check => check.id === 'gamefiles' && check.status === 'bad')
  if (warning) return [[t('Game files'), t('Fix needed')].join(' · '), [t('System'), t('Health')].join(' → ')]
  const gpu = compactGpuName(state.hardware?.gpu)
  const vram = state.hardware?.vramBytes
  return [firstRunReady() ? t('Ready to play') : firstRunPlayHint(), vram ? t('{0} · {1} VRAM', gpu, formatBytes(vram)) : gpu]
}

export function graphicsSummary(): string {
  const profile = activeConsoleProfile()
  const up = settingValue('upscaler')
  const provider = up === 'default' ? (isNvidiaGpu() ? 'dlss' : 'fsr') : up
  const mode = displayChoice('upscaler_mode')
  return [
    t(consoleField.choices!.find(([id]) => id === profile)![1]),
    provider === 'off' ? 'TAAU' :
      formatChoiceLabel(provider) + ' ' + formatChoiceLabel(mode === 'default' ? defaultUpscalerMode(state.config.launch.console) : mode),
    formatChoiceLabel(outputSize(state.config.launch.console, state.config.launch.resolution, state.hardware, state.config.launch.ultrawide)),
  ].join(listSeparator())
}

function enabledModsCount(): number | null {
  const list = state.mods
  if (!list) return null
  let count = 0
  if (!state.config.launch.disableNativeMods) {
    count += list.mods.filter(mod => mod.enabled).length
  }
  if (list.vise?.enabled) {
    count += list.vise.plugins.filter(plugin => plugin.enabled).length
    count += list.vise.scripts.filter(script => script.enabled).length
  }
  return count
}

function hasGameProblem(): boolean {
  return state.pathStates.gameDir.state !== 'ok' ||
    state.setupChecks.some(check => check.id === 'gamefiles' && check.status === 'bad')
}

function homeSceneSvg(): string {
  return `<svg class="home-scene" viewBox="0 0 960 220" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
    <defs>
      <linearGradient id="home-sky" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0%" stop-color="var(--bg)" stop-opacity="0.2"/>
        <stop offset="100%" stop-color="var(--bg-elevated)" stop-opacity="0.95"/>
      </linearGradient>
      <radialGradient id="home-sun" cx="76%" cy="56%" r="36%">
        <stop offset="0%" stop-color="var(--accent)" stop-opacity="0.55"/>
        <stop offset="45%" stop-color="var(--accent)" stop-opacity="0.16"/>
        <stop offset="100%" stop-color="var(--accent)" stop-opacity="0"/>
      </radialGradient>
    </defs>
    <rect width="960" height="220" fill="url(#home-sky)"/>
    <rect width="960" height="220" fill="url(#home-sun)"/>
    <circle cx="730" cy="124" r="34" fill="var(--accent)" opacity="0.82"/>
    <path d="M0 156 Q190 112 390 144 T780 128 L960 146 L960 220 L0 220 Z" fill="var(--surface)" opacity="0.72"/>
    <path d="M0 174 Q240 148 480 170 T960 164 L960 220 L0 220 Z" fill="var(--bg-elevated)" opacity="0.92"/>
    <path d="M0 192 Q260 182 520 194 T960 188 L960 220 L0 220 Z" fill="var(--surface-hover)" opacity="0.5"/>
  </svg>`
}

function renderGameProblem(): string {
  if (!hasGameProblem()) return ''
  const detail = state.pathStates.gameDir.state !== 'ok'
    ? state.pathStates.gameDir.detail
    : (state.setupChecks.find(check => check.id === 'gamefiles')?.detail || '')
  return `<section class="home-problem" id="home-game-problem" role="status">
    <span class="fact-mark" aria-hidden="true">${icons.warn}</span>
    <div class="home-problem-copy">
      <strong>${tx('Game folder')}</strong>
      <p><bdi>${esc(detail || state.config.paths.gameDir)}</bdi></p>
    </div>
    <button type="button" class="btn sm" id="home-fix-game" data-jump-settings="launcher" data-focus-path="gameDir">${tx('Change')}</button>
  </section>`
}

function renderPcCard(): string {
  const gpu = compactGpuName(state.hardware?.gpu)
  const vram = state.hardware?.vramBytes
  const gpuLine = vram ? t('{0} · {1} VRAM', gpu, formatBytes(vram)) : gpu
  const preparing = !!state.process?.active && state.process.kind === 'shaders'
  const ready = shadersReady()
  const shaderText = preparing ? t('Preparing shaders') : ready ? t('Shaders ready') : t('Not checked')
  const shaderAction = preparing || ready
    ? `<button type="button" class="btn sm ghost" data-tab="Logs">${tx('Logs')}</button>`
    : `<button type="button" class="btn sm" data-process="shaders">${tx('Prepare shaders')}</button>`
  const modsCount = enabledModsCount()
  const modsText = modsCount === null ? t('Not checked') : t('{0} enabled', modsCount)

  return `<section class="home-card" id="home-pc-card" aria-labelledby="home-pc-title">
    <div class="home-card-head">
      <h2 id="home-pc-title">${tx('This PC')}</h2>
      <button type="button" class="btn sm ghost" data-tab="System">${tx('System')}</button>
    </div>
    <dl class="home-facts">
      <div class="home-fact">
        <dt>${tx('Graphics')}</dt>
        <dd><bdi>${esc(gpuLine)}</bdi></dd>
        <button type="button" class="btn sm ghost" data-jump-settings="graphics">${tx('Change')}</button>
      </div>
      <div class="home-fact">
        <dt>${tx('Shaders')}</dt>
        <dd class="${ready ? 'is-ok' : ''}">${esc(shaderText)}</dd>
        ${shaderAction}
      </div>
      <div class="home-fact">
        <dt>${tx('Mods')}</dt>
        <dd>${esc(modsText)}</dd>
        <button type="button" class="btn sm ghost" data-tab="Mods">${tx('Mods')}</button>
      </div>
    </dl>
  </section>`
}

function renderSetupCard(): string {
  return `<section class="home-card" id="home-setup-card" aria-labelledby="home-setup-title">
    <div class="home-card-head">
      <h2 id="home-setup-title">${tx('Settings')}</h2>
      <button type="button" class="btn sm ghost" data-jump-settings="graphics">${tx('Settings')}</button>
    </div>
    <p class="home-card-summary"><bdi>${esc(graphicsSummary())}</bdi></p>
    <div class="home-card-actions">
      <button type="button" class="btn sm ghost" data-tab="Saves">${icons.folder}<span>${tx('Saves')}</span></button>
      <button type="button" class="btn sm ghost" data-jump-settings="launcher" data-focus-path="gameDir">${icons.settings}<span>${tx('Game folder')}</span></button>
    </div>
  </section>`
}

function homeSubtitle(): string {
  const [title, detail] = playHeading()
  if (isPlaying() || (state.process?.active && state.process.kind === 'shaders') || state.process?.crash) {
    return detail || graphicsSummary()
  }
  if (!firstRunReady()) return detail || title
  return graphicsSummary()
}

export function renderHome(): string {
  const [title] = playHeading()
  return `<div class="home-page">
    <section class="home-hero" aria-labelledby="home-title">
      <div class="home-hero-scrim" aria-hidden="true"></div>
      <div class="home-hero-body">
        <div class="home-hero-copy">
          <h1 id="home-title">${esc(title)}</h1>
          <p class="home-hero-tag">${esc(graphicsSummary())}</p>
        </div>
      </div>
    </section>
    <section class="home-launch-strip" aria-label="${tx('Play')}">
      <div class="launch-group home-launch-group">
        <button type="button" class="btn primary btn-launch" id="home-launch" data-action="hero-play" disabled>
          ${icons.play}<span>${tx('Play')}</span>
        </button>
        <button type="button" class="btn primary" id="home-launch-more" popovertarget="launch-menu" aria-label="${tx('More launch options')}" title="${tx('More launch options')}">${icons.chevron}</button>
      </div>
      <p class="home-hero-sub" id="home-sub"><bdi>${esc(homeSubtitle())}</bdi></p>
    </section>
    <div id="home-problem-slot">${renderGameProblem()}</div>
    <div class="home-grid-wrap">
      <div id="home-extra">${renderMoveCard()}</div>
      <div class="home-grid" id="home-grid">
        ${renderPcCard()}
        ${renderSetupCard()}
      </div>
    </div>
  </div>`
}

export function updateHome(): void {
  const titleEl = el('home-title')
  const subEl = el('home-sub')
  if (titleEl) titleEl.textContent = playHeading()[0]
  if (subEl) subEl.innerHTML = `<bdi>${esc(homeSubtitle())}</bdi>`
  updateMoveSlot()
  const problemSlot = el('home-problem-slot')
  if (problemSlot) {
    const html = renderGameProblem()
    if (problemSlot.innerHTML !== html) replaceContent(problemSlot, html)
  }
  const grid = el('home-grid')
  if (grid) {
    const html = `${renderPcCard()}${renderSetupCard()}`
    if (grid.innerHTML !== html) replaceContent(grid, html)
  }
}

export const homePage: Page = {
  render: renderHome,
  restoreFocus: true,
  update: updateHome,
}
