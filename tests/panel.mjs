import { createRequire } from 'node:module'
import { readFileSync, mkdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import assert from 'node:assert/strict'

const { chromium } = createRequire(import.meta.url)('playwright-core')
const root = fileURLToPath(new URL('..', import.meta.url))
const shots = process.env.SHOTS

function fake({ specifics, list, language }) {
  let lang = null
  const jql = 'project = DEMO AND status = "Validé" AND assignee = currentUser()'
  let extra = []
  const people = [
    { id: 'a1', name: 'Camille Martin', email: 'camille.martin@exemple.fr' },
    { id: 'a2', name: 'Camille Moreau', email: null },
  ]
  const po = { po: 'po@exemple.fr', po_name: 'Camille Martin' }
  const config = (m = {}) => {
    const c = { type: 'config', jira: 'DEMO', status: 'Validé', done: 'En production', ...po, specifics, extra, list, warning: '', candidates: [], jql }
    for (const k of ['jira', 'status', 'done', 'po', 'specifics']) if (k in m) c[k] = m[k].trim()
    if (m.pick) Object.assign(po, { po: c.po, po_name: c.po })
    else if (c.po === 'Camille') Object.assign(c, { po_name: '', warning: '2 personnes correspondent à « Camille ». Laquelle est le PO ?', candidates: people })
    return { ...c, po_name: c.po === po.po ? po.po_name : c.po_name }
  }
  const tickets = () => ({
    type: 'tickets',
    jql,
    site: 'exemple.atlassian.net',
    extra,
    tickets: [{ key: 'DEMO-1', title: 'Premier ticket', type: 'Story', extra: false }, { key: 'DEMO-2', title: 'Second ticket', type: 'Bug', extra: false }, ...extra.map((key) => ({ key, title: `Ticket ${key}`, type: 'Task', extra: true }))],
  })
  const answers = {
    ready: () => config(),
    save: (m) => (/^[A-Z][A-Z0-9_]+$/.test(m.jira.trim().toUpperCase()) ? config(m) : { type: 'error', for: 'save', message: `« ${m.jira} » n’est pas une clé de projet Jira : des majuscules, chiffres ou _, comme RM.` }),
    prepare: (m) => ({ ...config(m), type: 'opened' }),
    tickets,
    add: (m) => {
      extra = [...extra, m.key.trim().toUpperCase()]
      return tickets()
    },
    remove: (m) => {
      extra = extra.filter((k) => k !== m.key)
      return tickets()
    },
    account: () => ({ type: 'account-form' }),
  }
  const listeners = []
  window.sent = []
  window.emit = (m) => listeners.forEach((l) => l(m))
  window.squadron = {
    get lang() {
      return lang
    },
    language: language && ((speak) => setTimeout(() => speak((lang = language)), 30)),
    on: (l) => listeners.push(l),
    send: (m) => {
      window.sent.push(m)
      const reply = answers[m.type]
      if (reply) setTimeout(() => window.emit({ ...reply(m), to: m.to }), 20)
    },
  }
}

const browser = await chromium.launch()
const errors = []

async function open(locale, setup) {
  const ctx = await browser.newContext({ viewport: { width: 760, height: 900 }, locale })
  await ctx.route('http://panel.test/**', (route) => {
    const path = new URL(route.request().url()).pathname
    if (path === '/index.html') page.loads++
    const file = path === '/_squadron/kit.css' ? `${root}tests/kit.css` : `${root}panel${path}`
    route.fulfill({ body: readFileSync(file), contentType: file.endsWith('.css') ? 'text/css' : file.endsWith('.js') ? 'text/javascript' : 'text/html' })
  })
  const page = await ctx.newPage()
  page.loads = 0
  page.on('pageerror', (e) => errors.push(e.message))
  await page.addInitScript(fake, setup)
  await page.goto('http://panel.test/index.html')
  await page.locator('#jira:not([disabled])').waitFor()
  return page
}

const last = (page, type) => page.evaluate((type) => window.sent.filter((m) => m.type === type).at(-1), type)
const count = (page, type) => page.evaluate((type) => window.sent.filter((m) => m.type === type).length, type)

try {
  const jira = [{ site: 'exemple.atlassian.net', kind: 'jira' }]
  const text = 'Après le pipeline, attendre ma confirmation.\nPuis recetter chaque ticket.'
  const page = await open('fr-FR', { specifics: text, list: [...jira, { site: 'api.bitbucket.org', kind: 'bitbucket' }] })
  assert.equal(await page.getAttribute('html', 'lang'), 'fr')
  const field = page.getByLabel('Spécificités de déploiement')
  assert.equal(await field.inputValue(), text)
  assert.equal(await page.locator('#po').inputValue(), 'po@exemple.fr')
  assert.equal((await last(page, 'ready')).lang, 'fr')

  await page.getByText('Premier ticket').waitFor()
  assert.equal(await page.getByRole('link', { name: 'DEMO-2' }).getAttribute('href'), 'https://exemple.atlassian.net/browse/DEMO-2')
  await page.getByRole('textbox', { name: 'Ajouter un ticket' }).fill('demo-9')
  await page.getByRole('button', { name: 'Ajouter un ticket' }).click()
  await page.getByText('Ticket DEMO-9').waitFor()
  assert.equal((await last(page, 'add')).key, 'demo-9')
  await page.getByText('Tickets de cette MEP · 3').waitFor()
  await page.getByText('+ 1 ajouté').waitFor()
  await page.getByRole('button', { name: 'Retirer DEMO-9' }).click()
  await page.getByText('Ticket DEMO-9').waitFor({ state: 'detached' })
  await page.getByText('Tickets de cette MEP · 2').waitFor()

  await page.locator('#jira').fill('R M')
  await page.locator('#jira').press('Tab')
  await page.getByText('n’est pas une clé de projet Jira').waitFor()
  assert.equal(await page.locator('#jira').getAttribute('aria-invalid'), 'true')
  assert.ok(await page.getByText('Premier ticket').isVisible(), 'an invalid key keeps the tickets')
  await page.locator('#jira').fill('DEMO')
  await page.locator('#jira').press('Tab')
  await page.getByText('n’est pas une clé de projet Jira').waitFor({ state: 'detached' })

  await page.locator('#po').fill('Camille')
  await page.locator('#po').press('Tab')
  await page.getByText('Laquelle est le PO').waitFor()
  await page.getByRole('button', { name: 'Camille Moreau' }).click()
  await page.waitForFunction(() => window.sent.some((m) => m.pick))
  const picked = await last(page, 'save')
  assert.deepEqual([picked.po, picked.pick], ['Camille Moreau', 'a2'])
  await page.getByText('Laquelle est le PO').waitFor({ state: 'detached' })
  await page.locator('#po-state').getByText('Camille Moreau').waitFor()

  await field.fill('Attendre ma confirmation du déploiement <prod>.')
  await page.waitForFunction(() => window.sent.at(-1).type === 'save' && window.sent.at(-1).specifics.includes('<prod>'))
  await page.getByText(/Enregistré · \d\d:\d\d/).waitFor()

  await field.fill('Encore une étape.')
  await page.keyboard.press('Control+Enter')
  await page.waitForFunction(() => window.sent.some((m) => m.type === 'prepare'))
  const prepare = await last(page, 'prepare')
  assert.deepEqual([prepare.jira, prepare.status, prepare.done, prepare.po, prepare.specifics], ['DEMO', 'Validé', 'En production', 'Camille Moreau', 'Encore une étape.'])
  await page.getByText('Nouvel agent est ouvert').waitFor()
  assert.ok(await page.getByRole('button', { name: /Préparer la MEP/ }).isVisible(), 'the button stays in view')
  if (shots) {
    mkdirSync(shots, { recursive: true })
    await page.screenshot({ path: `${shots}/mep.png`, fullPage: true })
  }

  const switched = await open('fr-FR', { specifics: '', list: jira, language: 'en' })
  await switched.waitForFunction(() => location.hash === '#en' && document.documentElement.lang === 'en')
  await switched.getByLabel('Deployment specifics').waitFor()
  await switched.locator('#jira:not([disabled])').waitFor()
  assert.equal((await last(switched, 'ready')).lang, 'en')
  await switched.waitForTimeout(300)
  assert.equal(switched.loads, 2, 'one reload into Squadron’s language, no loop')

  const empty = await open('en-US', { specifics: '', list: jira })
  assert.equal(await empty.getByLabel('Deployment specifics').inputValue(), '')
  await empty.getByText('No Bitbucket account: you confirm the deployment').waitFor()
  await empty.getByRole('button', { name: 'Add', exact: true }).click()
  assert.equal((await last(empty, 'account')).kind, 'bitbucket')
  await empty.getByText('Waiting for Settings…').waitFor()
  await empty.evaluate(() => window.emit({ type: 'refresh' }))
  await empty.waitForFunction(() => window.sent.filter((m) => m.type === 'ready').length === 2)
  assert.equal(await count(empty, 'ready'), 2)
  assert.equal(await empty.locator('.state').textContent(), '', 'a refresh is not a save')
  if (shots) await empty.screenshot({ path: `${shots}/mep-en.png`, fullPage: true })
  assert.deepEqual(errors, [])
  console.log('panel: ok')
} finally {
  await browser.close()
}
