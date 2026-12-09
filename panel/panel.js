const me = Math.random().toString(36).slice(2)
const known = (l) => (l === 'en' || l === 'fr' ? l : null)
const lang = known(squadron.lang) || known(location.hash.slice(1)) || [...(navigator.languages ?? []), navigator.language, 'en'].map((l) => known((l || '').slice(0, 2).toLowerCase())).find(Boolean)
document.documentElement.lang = lang
// squadron.lang only comes after the page loaded: reload once in Squadron's language, kept in the hash so it never loops.
squadron.language?.((l) => {
  if (!known(l) || l === lang) return
  location.hash = l
  location.reload()
})
const plural = (n, one, many) => `${n} ${n === 1 ? one : many}`

const T =
  lang === 'fr'
    ? {
        loading: 'Chargement…',
        jira: 'Clé Jira',
        status: 'Bon pour la MEP',
        statusHint: 'Validé client',
        done: 'Statut après',
        doneHint: 'Inchangé',
        po: 'PO',
        poHint: 'Pas de réaffectation',
        accounts: 'Comptes',
        notSet: 'absent',
        add: 'Ajouter',
        addSite: 'Site Jira',
        waiting: 'En attente des Réglages…',
        specifics: 'Spécificités de déploiement',
        specificsHint: 'Rien de plus que la procédure.',
        lines: (n) => plural(n, 'ligne', 'lignes'),
        tickets: 'Tickets de cette MEP',
        ticketsN: (n) => `Tickets de cette MEP · ${n}`,
        openJira: 'Ouvrir dans Jira',
        refresh: 'Actualiser les tickets',
        looking: 'Recherche de vos tickets…',
        setup: 'Indiquez la clé Jira et le statut bon pour la MEP pour voir les tickets.',
        none: (s) => `Aucun de vos tickets n’est en « ${s} ».`,
        added: 'ajouté',
        remove: (k) => `Retirer ${k}`,
        addKey: 'RM-12',
        addTicket: 'Ajouter un ticket',
        plan: 'Ce que fait l’agent avec ces réglages',
        heads: ['#', 'Étape', 'Avec ces réglages', 'Attend'],
        steps: ['Tickets', 'Branche release', 'Pull request', 'Déploiement', 'Mise à jour Jira', 'Tag et nettoyage', 'Spécificités'],
        ticketsMiss: 'Il faut la clé Jira et son statut bon pour la MEP',
        plusAdded: (n) => ` + ${plural(n, 'ajouté', 'ajoutés')}`,
        release: (c) => [c('release/AAAAMMJJ_HHmm'), ' depuis main, merges ', c('--no-ff')],
        pull: (c) => [c('release → main'), ', ouverte avec votre compte'],
        deploy: 'Pipeline Bitbucket suivi jusqu’à sa réussite',
        deployMiss: 'Pas de compte Bitbucket : vous confirmez le déploiement',
        jiraRow: (done, po) => `Commentaire · → ${done || 'statut inchangé'} · → ${po || 'pas de réaffectation'}`,
        jiraMiss: 'Pas de compte Jira : vous mettez Jira à jour',
        tag: (c) => ['tag ', c('release/…'), ', branches supprimées, ', c('main → staging')],
        specificsRow: (n) => `${plural(n, 'ligne', 'lignes')}, après la procédure, priment sur elle`,
        noSpecifics: 'Aucune',
        go: 'votre feu vert',
        merge: 'votre merge',
        word: 'votre confirmation',
        notFound: (po) => `${po} (introuvable)`,
        prepare: 'Préparer la MEP',
        saving: 'Enregistrement…',
        saved: (t) => `Enregistré · ${t}`,
        notSaved: 'Non enregistré',
        opening: 'Ouverture de Nouvel agent…',
        opened: 'Nouvel agent est ouvert : lancez-le dans Squadron',
        saveKey: 'enregistrer',
        undoKey: 'annuler le champ',
      }
    : {
        loading: 'Loading…',
        jira: 'Jira key',
        status: 'Ready for release',
        statusHint: 'Approved by client',
        done: 'Status after',
        doneHint: 'Unchanged',
        po: 'Product owner',
        poHint: 'Not reassigned',
        accounts: 'Accounts',
        notSet: 'not set',
        add: 'Add',
        addSite: 'Jira site',
        waiting: 'Waiting for Settings…',
        specifics: 'Deployment specifics',
        specificsHint: 'Nothing beyond the procedure.',
        lines: (n) => plural(n, 'line', 'lines'),
        tickets: 'Tickets in this release',
        ticketsN: (n) => `Tickets in this release · ${n}`,
        openJira: 'Open in Jira',
        refresh: 'Refresh the tickets',
        looking: 'Looking for your tickets…',
        setup: 'Enter the Jira key and the ready status to see the tickets.',
        none: (s) => `None of your tickets is in “${s}”.`,
        added: 'added',
        remove: (k) => `Remove ${k}`,
        addKey: 'RM-12',
        addTicket: 'Add a ticket',
        plan: 'What the agent does with this setup',
        heads: ['#', 'Step', 'With this setup', 'Waits for'],
        steps: ['Tickets', 'Release branch', 'Pull request', 'Deployment', 'Jira update', 'Tag and cleanup', 'Specifics'],
        ticketsMiss: 'Needs the Jira key and its ready status',
        plusAdded: (n) => ` + ${n} added`,
        release: (c) => [c('release/YYYYMMDD_HHmm'), ' from main, ', c('--no-ff'), ' merges'],
        pull: (c) => [c('release → main'), ', opened with your account'],
        deploy: 'Bitbucket pipeline followed until it succeeds',
        deployMiss: 'No Bitbucket account: you confirm the deployment',
        jiraRow: (done, po) => `Comment · → ${done || 'status unchanged'} · → ${po || 'not reassigned'}`,
        jiraMiss: 'No Jira account: you update Jira yourself',
        tag: (c) => [c('release/…'), ' tag, branches deleted, ', c('main → staging')],
        specificsRow: (n) => `${plural(n, 'line', 'lines')}, given after the procedure, take precedence`,
        noSpecifics: 'None',
        go: 'your go',
        merge: 'your merge',
        word: 'your word',
        notFound: (po) => `${po} (not found)`,
        prepare: 'Prepare the release',
        saving: 'Saving…',
        saved: (t) => `Saved · ${t}`,
        notSaved: 'Not saved',
        opening: 'Opening New agent…',
        opened: 'New agent is open: start it in Squadron',
        saveKey: 'save',
        undoKey: 'undo field',
      }

const send = (type, extra = {}) => squadron.send({ ...extra, type, to: me, lang })

function h(tag, props = {}, ...children) {
  const el = document.createElement(tag)
  for (const [k, v] of Object.entries(props)) {
    if (v === undefined || v === null || v === false) continue
    if (k.startsWith('on')) el.addEventListener(k.slice(2), v)
    else if (k in el && !k.startsWith('aria')) el[k] = v
    else el.setAttribute(k, v)
  }
  el.append(...children.flat(Infinity).filter((c) => c !== null && c !== undefined && c !== false))
  return el
}

const ICONS = {
  release: '<circle cx="4" cy="4" r="1.6"/><circle cx="4" cy="12" r="1.6"/><circle cx="12" cy="8" r="1.6"/><path d="M4 5.6v4.8M5.6 4h1.9a3 3 0 0 1 3 3M5.6 12h1.9a3 3 0 0 0 3-3"/>',
  out: '<path d="M9.5 3H13v3.5M13 3 7.5 8.5M11 9.5V13H3V5h3.5"/>',
  plus: '<path d="M8 3.5v9M3.5 8h9"/>',
  check: '<path d="m3.5 8.5 3 3 6-7"/>',
  refresh: '<path d="M12.8 6.5A5 5 0 1 0 13 9M13 3.5v3h-3"/>',
  close: '<path d="m4.5 4.5 7 7M11.5 4.5l-7 7"/>',
}
const icon = (name) => {
  const s = h('span', { className: 'ic', 'aria-hidden': 'true' })
  s.innerHTML = `<svg viewBox="0 0 16 16" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">${ICONS[name]}</svg>`
  return s
}
const time = () => new Date().toTimeString().slice(0, 5)
const validKey = (k) => /^[A-Z][A-Z0-9_]+$/.test(k)

let d = null
let tickets = null
let ticketsFor = null
let ticketsSite = ''
let ticketsErr = ''
let pending = ''
let saving = false
let typing

const KEYS = ['jira', 'status', 'done', 'po', 'specifics']
const values = () => Object.fromEntries(KEYS.map((k) => [k, f[k].value]))
const save = (extra = {}) => {
  clearTimeout(typing)
  saving = true
  setState(T.saving)
  send('save', { ...values(), ...extra })
}
const prepare = () => {
  if (go.disabled) return
  clearTimeout(typing)
  setState(T.opening)
  send('prepare', values())
}
const undo = (e) => {
  if (e.key !== 'Escape' || !d) return
  e.target.value = d[e.target.id]
  paint()
}
const input = (id, placeholder, extra = {}) => h('input', { id, placeholder, disabled: true, onchange: () => save(), oninput: paint, onkeydown: undo, ...extra })
const f = {
  jira: input('jira', 'RM', { className: 'key', autocapitalize: 'characters', spellcheck: false, 'aria-describedby': 'jira-err' }),
  status: input('status', T.statusHint),
  done: input('done', T.doneHint),
  po: input('po', T.poHint, { 'aria-describedby': 'po-state' }),
  specifics: h('textarea', {
    id: 'specifics',
    disabled: true,
    placeholder: T.specificsHint,
    onkeydown: undo,
    oninput: () => {
      clearTimeout(typing)
      setState(T.saving)
      typing = setTimeout(save, 400)
      paint()
    },
  }),
}

const lab = (id, text) => h('label', { className: 'lab', htmlFor: id }, text)
const jiraErr = h('p', { className: 'err', id: 'jira-err', role: 'alert' })
const poState = h('div', { className: 'po-state', id: 'po-state' })
const specMeta = h('span', { className: 'mono dim' })
const accounts = h('div', { className: 'accounts' })
const ticketsHead = h('h2', { className: 'lab', id: 'tickets-head' }, T.tickets)
const jiraLink = h('a', { className: 'out', hidden: true }, T.openJira, icon('out'))
const loadTickets = () => {
  ticketsFor = d.jql
  tickets = null
  ticketsErr = ''
  paintTickets()
  if (d.jql) send('tickets')
}
const refresh = h('button', { className: 'icon', title: T.refresh, 'aria-label': T.refresh, hidden: true, onclick: () => loadTickets() }, icon('refresh'))
const list = h('div', { className: 'list', 'aria-live': 'polite' })
const addKey = h('input', { className: 'key', placeholder: T.addKey, 'aria-label': T.addTicket, spellcheck: false, autocapitalize: 'characters', onkeydown: (e) => e.key === 'Enter' && addTicket() })
const addBtn = h('button', { onclick: () => addTicket() }, icon('plus'), T.addTicket)
const addErr = h('p', { className: 'err add-err', role: 'alert' })
const addRow = h('div', { className: 'add', hidden: true }, addKey, addBtn)
function addTicket() {
  if (!addKey.value.trim() || addBtn.disabled) return
  addBtn.disabled = true
  addErr.textContent = ''
  send('add', { key: addKey.value })
}
const plan = h('tbody')
const stateLine = h('span', { className: 'state', role: 'status' })
const go = h('button', { className: 'primary', disabled: true, onclick: prepare, 'aria-keyshortcuts': 'Control+Enter' }, icon('release'), T.prepare, h('kbd', {}, 'Ctrl ↵'))

document.getElementById('app').append(
  h(
    'div',
    { className: 'sheet' },
    h(
      'div',
      { className: 'col' },
      h('div', { className: 'pair' }, h('div', {}, lab('jira', T.jira), f.jira), h('div', {}, lab('status', T.status), f.status)),
      jiraErr,
      h('div', {}, lab('done', T.done), f.done),
      h('div', {}, lab('po', T.po), f.po, poState),
      h('div', {}, h('span', { className: 'lab' }, T.accounts), accounts),
    ),
    h('div', { className: 'col spec' }, h('div', { className: 'spec-head' }, lab('specifics', T.specifics), specMeta), f.specifics),
  ),
  h('section', { className: 'tickets', 'aria-labelledby': 'tickets-head' }, h('div', { className: 'tickets-head' }, ticketsHead, jiraLink, refresh), list, addRow, addErr),
  h(
    'table',
    { className: 'plan' },
    h('caption', {}, h('span', { className: 'lab' }, T.plan)),
    h('thead', {}, h('tr', {}, T.heads.map((t) => h('th', { scope: 'col' }, t)))),
    plan,
  ),
  h('footer', { className: 'bar' }, go, stateLine, h('span', { className: 'keys mono dim' }, h('kbd', {}, 'Ctrl S'), ` ${T.saveKey}`, h('kbd', {}, 'Esc'), ` ${T.undoKey}`)),
)

document.addEventListener('keydown', (e) => {
  if (!(e.ctrlKey || e.metaKey)) return
  if (e.key === 'Enter') {
    e.preventDefault()
    prepare()
  } else if (e.key === 's' || e.key === 'S') {
    e.preventDefault()
    if (d) save()
  }
})

function setState(text, tone = '') {
  stateLine.className = `state ${tone}`
  stateLine.replaceChildren(tone === 'ok' ? icon('check') : '', text)
}

function paint() {
  const v = values()
  const key = v.jira.trim().toUpperCase()
  const status = v.status.trim()
  go.disabled = !(d && key && status)
  const n = v.specifics.trim() ? v.specifics.trim().split('\n').length : 0
  specMeta.textContent = `${T.lines(n)} · ${v.specifics.length}`
  if (!d) return
  const jql = d.jql && key === d.jira && status === d.status ? d.jql : validKey(key) && status ? `project = ${key} AND status = "${status}" AND assignee = currentUser()` : ''
  const po = !v.po.trim() ? '' : v.po.trim() !== d.po || d.candidates.length ? v.po.trim() : d.po_name || T.notFound(d.po)
  const jira = d.list.some((a) => a.kind === 'jira')
  const bitbucket = d.list.some((a) => a.kind === 'bitbucket')
  const code = (t) => h('code', { title: t }, t)
  const miss = (t) => h('span', { className: 'miss' }, t)
  const rows = [
    [jql ? [code(jql), d.extra.length ? T.plusAdded(d.extra.length) : ''] : miss(T.ticketsMiss), T.go],
    [T.release(code)],
    [T.pull(code), T.merge],
    bitbucket ? [T.deploy] : [miss(T.deployMiss), T.word],
    [jira ? T.jiraRow(v.done.trim(), po) : miss(T.jiraMiss)],
    [T.tag(code)],
    [n ? T.specificsRow(n) : h('span', { className: 'dim' }, T.noSpecifics)],
  ]
  plan.replaceChildren(
    ...rows.map(([what, who], i) =>
      h(
        'tr',
        {},
        h('td', {}, h('span', { className: 'mono dim' }, i < 6 ? i + 1 : '+')),
        h('td', {}, T.steps[i]),
        h('td', {}, what),
        h('td', {}, who ? h('span', { className: 'who' }, who) : h('span', { className: 'dim' }, '—')),
      ),
    ),
  )
}

function paintPo() {
  poState.className = 'po-state'
  poState.setAttribute('role', d.warning ? 'alert' : 'status')
  if (d.candidates.length) {
    poState.classList.add('decide')
    poState.replaceChildren(
      h('p', {}, h('span', { className: 'wait-dot', 'aria-hidden': 'true' }), d.warning),
      h(
        'div',
        { className: 'picks' },
        d.candidates.map((c) =>
          h(
            'button',
            {
              title: c.email || '',
              onclick: () => {
                f.po.value = c.name
                save({ pick: c.id })
              },
            },
            c.name,
          ),
        ),
      ),
    )
  } else if (d.warning) {
    poState.classList.add('err')
    poState.replaceChildren(d.warning)
  } else poState.replaceChildren(d.po_name ? h('span', { className: 'okt' }, icon('check'), d.po_name) : '')
}

function paintAccounts() {
  const jira = d.list.filter((a) => a.kind === 'jira')
  const bitbucket = d.list.find((a) => a.kind === 'bitbucket')
  const add = (kind, label) =>
    h(
      'button',
      {
        className: 'mini',
        disabled: !!pending,
        onclick: () => {
          pending = kind
          send('account', { kind })
          paintAccounts()
        },
      },
      icon('plus'),
      pending === kind ? T.waiting : label,
    )
  const row = (name, a, kind) =>
    h('div', { className: 'acc' }, h('span', { className: a ? 'dot on' : 'dot', 'aria-hidden': 'true' }), h('span', {}, name), a ? h('span', { className: 'mono dim' }, a.site) : [h('span', { className: 'dim' }, T.notSet), add(kind, T.add)])
  accounts.replaceChildren(...(jira.length ? jira.map((a) => row('Jira', a)) : [row('Jira', null, 'jira')]), row('Bitbucket', bitbucket, 'bitbucket'), ...(jira.length ? [h('div', { className: 'acc' }, add('jira', T.addSite))] : []))
}

function paintTickets() {
  const ready = !!d?.jql
  refresh.hidden = addRow.hidden = !ready
  jiraLink.hidden = !(ready && ticketsSite)
  if (ready && ticketsSite) jiraLink.href = `https://${ticketsSite}/issues/?jql=${encodeURIComponent(d.jql)}`
  ticketsHead.textContent = T.tickets
  if (!ready) return list.replaceChildren(h('p', { className: 'dim' }, T.setup))
  if (tickets === null) return list.replaceChildren(h('p', { className: 'dim' }, T.looking))
  const rows = [...tickets]
  for (const key of d.extra) if (!rows.some((t) => t.key === key)) rows.push({ key, title: '', extra: true })
  ticketsHead.textContent = T.ticketsN(rows.length)
  const keyOf = (k) => (ticketsSite ? h('a', { className: 'tkey', href: `https://${ticketsSite}/browse/${k}` }, k) : h('span', { className: 'tkey' }, k))
  list.replaceChildren(
    ...[
      ticketsErr ? h('p', { className: 'err' }, ticketsErr) : null,
      rows.length
        ? h(
            'ul',
            {},
            rows.map((t) =>
              h(
                'li',
                {},
                keyOf(t.key),
                h('span', { className: 'ttitle', title: t.title }, t.title),
                t.type ? h('span', { className: 'chip' }, t.type) : null,
                t.extra ? [h('span', { className: 'chip added' }, T.added), h('button', { className: 'icon', title: T.remove(t.key), 'aria-label': T.remove(t.key), onclick: () => send('remove', { key: t.key }) }, icon('close'))] : null,
              ),
            ),
          )
        : ticketsErr
          ? null
          : h('p', { className: 'dim' }, T.none(d.status)),
    ].filter(Boolean),
  )
}

squadron.on((msg) => {
  if (!msg) return
  if (msg.type === 'refresh') {
    pending = ''
    ticketsFor = null
    send('ready')
    return
  }
  if (msg.to !== me || msg.type === 'account-form') return
  if (msg.type === 'tickets') {
    addBtn.disabled = false
    if (!d || msg.jql !== d.jql) return
    d.extra = msg.extra
    tickets = msg.tickets
    ticketsSite = msg.site || ''
    ticketsErr = ''
    addKey.value = ''
    addErr.textContent = ''
    paintTickets()
    paint()
  } else if (msg.type === 'config' || msg.type === 'opened') {
    const first = !d
    d = msg
    if (first) for (const k of KEYS) Object.assign(f[k], { value: d[k], disabled: false })
    jiraErr.textContent = ''
    f.jira.removeAttribute('aria-invalid')
    if (msg.type === 'opened') setState(T.opened, 'ok')
    else if (saving) setState(T.saved(time()))
    else if (first) setState('')
    saving = false
    paintPo()
    paintAccounts()
    paint()
    if (d.jql !== ticketsFor) loadTickets()
    else paintTickets()
  } else if (msg.type === 'error') {
    if (msg.for === 'save' || msg.for === 'prepare') saving = false
    if (msg.for === 'tickets') {
      tickets = []
      ticketsErr = msg.message
      paintTickets()
    } else if (msg.for === 'add' || msg.for === 'remove') {
      addBtn.disabled = false
      addErr.textContent = msg.message
    } else if (msg.for === 'account') {
      pending = ''
      if (d) paintAccounts()
      setState(msg.message, 'err')
    } else if (f.jira.value.trim() && !validKey(f.jira.value.trim().toUpperCase())) {
      jiraErr.textContent = msg.message
      f.jira.setAttribute('aria-invalid', 'true')
      setState(T.notSaved, 'err')
    } else setState(msg.message, 'err')
  }
})

setState(T.loading)
paint()
send('ready')
