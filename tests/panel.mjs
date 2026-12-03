import { createRequire } from 'node:module'
import { readFileSync, mkdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import assert from 'node:assert/strict'

const { chromium } = createRequire(import.meta.url)('playwright-core')
const root = fileURLToPath(new URL('..', import.meta.url))
const shots = process.env.SHOTS

function fake(specifics) {
  const config = (m = {}) => ({ type: 'config', jira: 'DEMO', status: 'Validé', done: 'En production', po: 'po@exemple.fr', po_name: 'Camille Martin', specifics: m.specifics ?? specifics, accounts: 1, bitbucket: true, warning: '', jql: 'project = DEMO AND status = "Validé" AND assignee = currentUser()' })
  const answers = { ready: () => config(), save: config, prepare: (m) => ({ ...config(m), type: 'opened' }) }
  const listeners = []
  window.sent = []
  window.squadron = {
    on: (l) => listeners.push(l),
    send: (m) => {
      window.sent.push(m)
      const reply = answers[m.type]
      if (reply) setTimeout(() => listeners.forEach((l) => l({ ...reply(m), to: m.to })), 20)
    },
  }
}

const browser = await chromium.launch()
const errors = []

async function open(locale, specifics) {
  const ctx = await browser.newContext({ viewport: { width: 760, height: 900 }, locale })
  await ctx.route('http://panel.test/**', (route) => {
    const path = new URL(route.request().url()).pathname
    const file = path === '/_squadron/kit.css' ? `${root}tests/kit.css` : `${root}panel${path}`
    route.fulfill({ body: readFileSync(file), contentType: file.endsWith('.css') ? 'text/css' : file.endsWith('.js') ? 'text/javascript' : 'text/html' })
  })
  const page = await ctx.newPage()
  page.on('pageerror', (e) => errors.push(e.message))
  await page.addInitScript(fake, specifics)
  await page.goto('http://panel.test/index.html')
  await page.locator('.form').waitFor()
  return page
}

const last = (page, type) => page.evaluate((type) => window.sent.filter((m) => m.type === type).at(-1), type)

try {
  const text = 'Après le pipeline, attendre ma confirmation.\nPuis recetter chaque ticket.'
  const page = await open('fr-FR', text)
  const field = page.getByLabel('Spécificités de déploiement')
  assert.equal(await field.inputValue(), text)
  assert.equal(await page.locator('#po').inputValue(), 'po@exemple.fr')

  await field.fill('Attendre ma confirmation du déploiement <prod>.')
  await page.waitForFunction(() => window.sent.some((m) => m.type === 'save'))
  assert.equal((await last(page, 'save')).specifics, 'Attendre ma confirmation du déploiement <prod>.')

  await field.fill('Encore une étape.')
  await page.getByRole('button', { name: 'Préparer la MEP' }).click()
  await page.waitForFunction(() => window.sent.some((m) => m.type === 'prepare'))
  const prepare = await last(page, 'prepare')
  assert.deepEqual([prepare.jira, prepare.status, prepare.done, prepare.po, prepare.specifics], ['DEMO', 'Validé', 'En production', 'po@exemple.fr', 'Encore une étape.'])
  await page.getByText('La fenêtre Nouvel agent est ouverte').waitFor()
  if (shots) {
    mkdirSync(shots, { recursive: true })
    await page.screenshot({ path: `${shots}/mep.png`, fullPage: true })
  }

  const empty = await open('en-US', '')
  assert.equal(await empty.getByLabel('Deployment specifics').inputValue(), '')
  assert.deepEqual(errors, [])
  console.log('panel: ok')
} finally {
  await browser.close()
}
