const me = Math.random().toString(36).slice(2)
const lang = (navigator.language || 'en').toLowerCase()
const fr = lang.startsWith('fr')

const T = fr
  ? {
      title: 'MEP',
      loading: 'Chargement…',
      jira: 'Projet Jira',
      jiraHint: 'RM',
      status: 'Statut « bon pour la MEP »',
      statusHint: 'Validé client',
      query: 'Les tickets de ce projet dans ce statut et qui vous sont affectés :',
      empty: 'Indiquez le projet Jira et le statut qui veut dire « bon pour la MEP » dans ce projet.',
      after: 'Après la MEP, l’agent commente les tickets livrés, puis les passe dans ce statut et les réaffecte à ce PO. Laissez vide ce que vous ne voulez pas.',
      done: 'Statut après la MEP',
      doneHint: 'Mis en production',
      po: 'PO du projet',
      poHint: 'Nom ou e-mail',
      poName: (n) => `Réaffectés à ${n}`,
      specifics: 'Spécificités de déploiement',
      specificsHint: 'Étapes ou conditions propres à ce projet, données à l’agent avec la procédure : elles priment sur elle là où elles la complètent. Par exemple : après le pipeline, attendre que je confirme le déploiement avant de mettre à jour Jira.',
      noAccount: 'Pour mettre à jour Jira, ajoutez votre compte dans Réglages › Extensions › MEP.',
      noBitbucket: 'Pour suivre le pipeline de déploiement, ajoutez un compte Bitbucket (serveur api.bitbucket.org) dans Réglages › Extensions › MEP.',
      prepare: 'Préparer la MEP',
      how: 'Un agent cherche les tickets, vérifie que leurs features existent et sont passées en staging, puis attend votre feu vert. Il crée ensuite la release depuis main, y merge les features et ouvre la PR vers main. Vous la mergez vous-même : l’agent suit alors le pipeline de déploiement et vous en donne le lien. Une fois la production déployée, il met à jour les tickets Jira, pose le tag, supprime les branches livrées et merge main dans staging.',
      opened: 'La fenêtre Nouvel agent est ouverte : lancez l’agent, il vous montrera les tickets avant de toucher aux branches.',
    }
  : {
      title: 'Production release',
      loading: 'Loading…',
      jira: 'Jira project',
      jiraHint: 'RM',
      status: 'Status that means “ready for production”',
      statusHint: 'Approved by client',
      query: 'The tickets of this project in this status and assigned to you:',
      empty: 'Enter the Jira project and the status that means “ready for production” in this project.',
      after: 'After the release, the agent comments on the delivered tickets, then moves them to this status and assigns them to this PO. Leave empty what you do not want.',
      done: 'Status after the release',
      doneHint: 'In production',
      po: 'Product owner of the project',
      poHint: 'Name or e-mail',
      poName: (n) => `Assigned to ${n}`,
      specifics: 'Deployment specifics',
      specificsHint: 'Steps or conditions of this project, given to the agent with the procedure: they take precedence over it where they add to it. For example: after the pipeline, wait for me to confirm the deployment before updating Jira.',
      noAccount: 'To update Jira, add your account in Settings › Extensions › Production release.',
      noBitbucket: 'To follow the deployment pipeline, add a Bitbucket account (server api.bitbucket.org) in Settings › Extensions › Production release.',
      prepare: 'Prepare the release',
      how: 'An agent finds the tickets, checks that their features exist and went through staging, then waits for your go. It then creates the release from main, merges the features into it and opens the pull request to main. You merge it yourself: the agent then follows the deployment pipeline and gives you its link. Once production is deployed, it updates the Jira tickets, tags main, deletes the delivered branches and merges main into staging.',
      opened: 'The New agent window is open: start the agent, it will show you the tickets before touching any branch.',
    }

const send = (type, extra = {}) => squadron.send({ ...extra, type, to: me, lang })

function h(tag, props = {}, ...children) {
  const el = document.createElement(tag)
  for (const [k, v] of Object.entries(props)) {
    if (v === undefined || v === null || v === false) continue
    if (k.startsWith('on')) el.addEventListener(k.slice(2), v)
    else if (k in el) el[k] = v
    else el.setAttribute(k, v)
  }
  el.append(...children.flat(Infinity).filter((c) => c !== null && c !== undefined && c !== false))
  return el
}

const values = () => ({ jira: jira.value, status: status.value, done: done.value, po: po.value, specifics: specifics.value })
const save = () => send('save', values())
const input = (id, placeholder) => h('input', { id, placeholder, onchange: save, oninput: () => ready() })
const jira = h('input', { id: 'jira', placeholder: T.jiraHint, autocapitalize: 'characters', onchange: save, oninput: () => ready() })
const status = input('status', T.statusHint)
const done = input('done', T.doneHint)
const po = input('po', T.poHint)
let typing
const specifics = h('textarea', { id: 'specifics', rows: 14, oninput: () => { clearTimeout(typing); typing = setTimeout(save, 400) } })
const poName = h('span', { className: 'hint muted' })
const account = h('p', { className: 'hint' })
const query = h('div', { className: 'query' })
const button = h('button', { className: 'primary', disabled: true, onclick: () => { note.textContent = ''; send('prepare', values()) } }, T.prepare)
const ready = () => (button.disabled = !(jira.value.trim() && status.value.trim()))
const loading = h('span', { className: 'status muted', role: 'status' }, T.loading)
const error = h('p', { className: 'error', role: 'alert' })
const note = h('p', { className: 'hint' })
const form = h('div', { className: 'form', hidden: true }, h('label', {}, T.jira, jira), h('label', {}, T.status, status), query, h('p', { className: 'hint muted' }, T.after), h('label', {}, T.done, done), h('label', {}, T.po, po, poName), h('label', {}, T.specifics, h('span', { className: 'hint muted' }, T.specificsHint), specifics), account, h('div', { className: 'bar' }, button))

document.getElementById('app').append(h('header', { className: 'bar' }, h('strong', {}, T.title), loading), form, error, note, h('p', { className: 'hint muted' }, T.how))

function show(d) {
  if (form.hidden) {
    jira.value = d.jira
    status.value = d.status
    done.value = d.done
    po.value = d.po
    specifics.value = d.specifics
    form.hidden = false
    loading.textContent = ''
  }
  query.replaceChildren(...(d.jql ? [h('p', { className: 'hint muted' }, T.query), h('pre', {}, d.jql)] : [h('p', { className: 'hint muted' }, T.empty)]))
  poName.textContent = d.po_name ? T.poName(d.po_name) : ''
  account.textContent = [d.accounts ? '' : T.noAccount, d.bitbucket ? '' : T.noBitbucket].filter(Boolean).join(' ')
  ready()
}

squadron.on((msg) => {
  if (!msg || msg.to !== me) return
  if (msg.type === 'config' || msg.type === 'opened') {
    error.textContent = msg.warning || ''
    if (msg.type === 'opened') note.textContent = T.opened
    show(msg)
  } else if (msg.type === 'error') {
    error.textContent = msg.message
    query.replaceChildren()
    if (form.hidden) show({ jira: '', status: '', done: '', po: '', specifics: '', jql: '', accounts: 1, bitbucket: true })
  }
})

send('ready')
