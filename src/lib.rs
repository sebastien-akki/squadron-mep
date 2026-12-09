use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use squadron_extension_api::{Account, Agent, Extension, Request, host, squadron_extension};

struct Mep;

fn fr() -> bool {
    !cfg!(test) && host::state_get("lang").as_deref() == Some("fr")
}

macro_rules! t {
    ($fr:literal, $en:literal $(, $a:expr)*) => {
        if fr() { format!($fr $(, $a)*) } else { format!($en $(, $a)*) }
    };
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Config {
    jira: String,
    status: String,
    done: String,
    po: String,
    po_id: String,
    po_name: String,
    specifics: String,
    extra: Vec<String>,
}

fn config(project: &str) -> Config {
    host::state_get(&format!("mep:{project}")).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn save(project: &str, c: &Config) {
    host::state_set(&format!("mep:{project}"), serde_json::to_string(c).ok().as_deref());
}

fn valid_key(key: &str) -> bool {
    key.len() >= 2 && key.starts_with(|c: char| c.is_ascii_uppercase()) && key.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

fn valid_ticket(key: &str) -> bool {
    key.rsplit_once('-').is_some_and(|(p, n)| valid_key(p) && !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

fn jql(c: &Config) -> String {
    if !valid_key(&c.jira) || c.status.is_empty() {
        return String::new();
    }
    format!("project = {} AND status = \"{}\" AND assignee = currentUser()", c.jira, c.status.replace('\\', "\\\\").replace('"', "\\\""))
}

fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn same(v: &Value, text: &str) -> bool {
    v.as_str().is_some_and(|s| s.to_lowercase() == text.to_lowercase())
}

fn field(a: &Account, id: &str) -> String {
    a.fields.iter().find(|(k, _)| k == id).map(|(_, v)| v.clone()).unwrap_or_default()
}

const BITBUCKET: &str = "api.bitbucket.org";

fn is_bitbucket(a: &Account) -> bool {
    field(a, "site") == BITBUCKET
}

fn jira_accounts() -> Vec<Account> {
    host::accounts().into_iter().filter(|a| !is_bitbucket(a)).collect()
}

fn call(a: &Account, method: &str, path: &str, body: Option<Value>) -> Result<(u16, Value), String> {
    fetch(a, method, format!("https://{}/rest/api/{path}", field(a, "site")), body)
}

fn fetch(a: &Account, method: &str, url: String, body: Option<Value>) -> Result<(u16, Value), String> {
    let r = host::fetch(&Request {
        method: method.into(),
        url,
        headers: vec![
            ("Authorization".into(), format!("Basic {{{{base64:{0}.email:{0}.token}}}}", a.id)),
            ("Content-Type".into(), "application/json".into()),
            ("Accept".into(), "application/json".into()),
        ],
        body: body.map(|b| b.to_string()),
    })?;
    Ok((r.status, serde_json::from_str(&r.body).unwrap_or_default()))
}

fn why(status: u16, body: &Value) -> String {
    let mut m: Vec<&str> = body["errorMessages"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    m.extend(body["errors"].as_object().into_iter().flatten().filter_map(|(_, v)| v.as_str()));
    if m.is_empty() { format!("Jira {status}") } else { format!("Jira {status}: {}", m.join(" ")) }
}

fn site(jira: &str, panel: bool) -> Result<Account, String> {
    let fr = panel && fr();
    let accounts = jira_accounts();
    if accounts.is_empty() {
        return Err(if fr {
            "Aucun compte Jira dans l’extension MEP.".into()
        } else {
            "No Jira account in the Production release extension: the user adds one in Settings › Extensions › Production release.".into()
        });
    }
    accounts.into_iter().find(|a| matches!(call(a, "GET", &format!("3/project/{jira}"), None), Ok((200, _)))).ok_or_else(|| {
        if fr { format!("Le projet Jira {jira} est introuvable avec les comptes de l’extension MEP.") } else { format!("Jira project {jira} not found with the accounts of the Production release extension.") }
    })
}

fn pick(users: &Value, q: &str) -> Result<(String, String), Vec<Value>> {
    let users: Vec<&Value> = users.as_array().into_iter().flatten().filter(|u| u["active"].as_bool() != Some(false) && u["accountType"].as_str().unwrap_or("atlassian") == "atlassian").collect();
    let found = match users.iter().find(|u| same(&u["displayName"], q) || same(&u["emailAddress"], q)) {
        Some(u) => *u,
        None if users.len() == 1 => users[0],
        None => return Err(users.iter().map(|u| json!({ "id": u["accountId"], "name": u["displayName"], "email": u["emailAddress"] })).collect()),
    };
    Ok((found["accountId"].as_str().unwrap_or_default().into(), found["displayName"].as_str().unwrap_or_default().into()))
}

fn find_po(jira: &str, q: &str) -> Result<(String, String), (String, Vec<Value>)> {
    let a = site(jira, true).map_err(|e| (e, vec![]))?;
    let (s, users) = call(&a, "GET", &format!("3/user/assignable/search?project={jira}&query={}&maxResults=20", encode(q)), None).map_err(|e| (e, vec![]))?;
    if s != 200 {
        return Err((why(s, &users), vec![]));
    }
    pick(&users, q).map_err(|people| {
        let text = if people.is_empty() {
            t!("Personne d’assignable dans {} ne correspond à «\u{202f}{}\u{202f}».", "Nobody assignable in {} matches “{}”.", jira, q)
        } else {
            t!("{} personnes correspondent à «\u{202f}{}\u{202f}». Laquelle est le PO\u{a0}?", "{} people match “{}”. Which one is the product owner?", people.len(), q)
        };
        (text, people)
    })
}

fn transition<'a>(issue: &'a Value, done: &str) -> Result<Option<&'a str>, Vec<String>> {
    if same(&issue["fields"]["status"]["name"], done) {
        return Ok(None);
    }
    let ts = issue["transitions"].as_array().map(Vec::as_slice).unwrap_or_default();
    ts.iter()
        .find(|t| same(&t["to"]["name"], done))
        .or_else(|| ts.iter().find(|t| same(&t["name"], done)))
        .map(|t| Some(t["id"].as_str().unwrap_or_default()))
        .ok_or_else(|| ts.iter().filter_map(|t| t["to"]["name"].as_str().map(String::from)).collect())
}

fn step(what: String, r: Result<(u16, Value), String>, ok: u16) -> String {
    match r {
        Ok((s, _)) if s == ok => what,
        Ok((s, b)) => format!("{what} FAILED: {}", why(s, &b)),
        Err(e) => format!("{what} FAILED: {e}"),
    }
}

fn update(a: &Account, key: &str, comment: &str, c: &Config) -> Vec<String> {
    let mut out = Vec::new();
    if !comment.is_empty() {
        out.push(step("comment added".into(), call(a, "POST", &format!("2/issue/{key}/comment"), Some(json!({ "body": comment }))), 201));
    }
    if !c.done.is_empty() {
        out.push(match call(a, "GET", &format!("3/issue/{key}?fields=status&expand=transitions"), None) {
            Ok((200, issue)) => match transition(&issue, &c.done) {
                Ok(None) => format!("already in {}", c.done),
                Ok(Some(id)) => step(format!("moved to {}", c.done), call(a, "POST", &format!("3/issue/{key}/transitions"), Some(json!({ "transition": { "id": id } }))), 204),
                Err(to) => format!("move to {} FAILED: from its status it can only go to {}", c.done, to.join(", ")),
            },
            Ok((s, b)) => format!("move to {} FAILED: {}", c.done, why(s, &b)),
            Err(e) => format!("move to {} FAILED: {e}", c.done),
        });
    }
    if !c.po_id.is_empty() {
        out.push(step(format!("assigned to {}", c.po_name), call(a, "PUT", &format!("3/issue/{key}/assignee"), Some(json!({ "accountId": c.po_id }))), 204));
    }
    out
}

fn update_tickets(agent: &Agent, input: &str) -> Result<String, String> {
    let input: Value = serde_json::from_str(input).map_err(|e| e.to_string())?;
    let c = config(&agent.project);
    if !valid_key(&c.jira) {
        return Err("This project has no Jira key in the Production release panel.".into());
    }
    let keys: Vec<&str> = input["keys"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    if keys.is_empty() {
        return Err("Give the keys of the delivered tickets.".into());
    }
    if let Some(k) = keys.iter().find(|k| !valid_ticket(k)) {
        return Err(format!("{k} is not a Jira ticket key."));
    }
    let comment = input["comment"].as_str().unwrap_or_default().trim();
    let a = site(&c.jira, false)?;
    Ok(keys.iter().map(|k| format!("{k}: {}", update(&a, k, comment, &c).join("; "))).collect::<Vec<_>>().join("\n"))
}

fn repo(s: &str) -> Option<(String, String)> {
    let s = s.trim().trim_end_matches('/').trim_end_matches(".git");
    let path = match s.find("bitbucket.org") {
        Some(i) => s[i + "bitbucket.org".len()..].trim_start_matches([':', '/']),
        None if s.contains("://") || s.contains('@') => return None,
        None => s,
    };
    let (ws, slug) = path.split_once('/')?;
    let ok = |p: &str| !p.is_empty() && p != "." && p != ".." && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    (ok(ws) && ok(slug)).then(|| (ws.to_string(), slug.to_string()))
}

fn state(s: &Value) -> String {
    match s["name"].as_str().unwrap_or_default() {
        "COMPLETED" => s["result"]["name"].as_str().unwrap_or("COMPLETED").to_string(),
        _ if s["stage"]["name"] == "PAUSED" => "PAUSED".into(),
        "PENDING" | "READY" => "PENDING".into(),
        _ => "RUNNING".into(),
    }
}

fn report(ws: &str, slug: &str, run: &Value, steps: &Value) -> (String, Value) {
    let status = state(&run["state"]);
    let n = run["build_number"].as_u64().unwrap_or_default();
    let url = format!("https://bitbucket.org/{ws}/{slug}/pipelines/results/{n}");
    let steps: Vec<(String, String)> = steps["values"].as_array().into_iter().flatten().map(|s| (s["name"].as_str().unwrap_or("?").to_string(), state(&s["state"]))).collect();
    let current = steps.iter().find(|(_, s)| !matches!(s.as_str(), "SUCCESSFUL" | "PENDING" | "NOT_RUN")).map(|(name, _)| name.clone()).unwrap_or_default();
    let commit: String = run["target"]["commit"]["hash"].as_str().unwrap_or_default().chars().take(7).collect();
    let mut text = format!("Pipeline #{n} of {ws}/{slug} on {} ({commit}): {status}\n{url}", run["target"]["ref_name"].as_str().unwrap_or("?"));
    if !steps.is_empty() {
        text += "\nSteps:";
        for (name, s) in &steps {
            text += &format!("\n- {name}: {s}");
        }
    }
    let (word, tone) = match status.as_str() {
        "SUCCESSFUL" => (t!("réussi", "succeeded"), "ok"),
        "RUNNING" | "PENDING" => (t!("en cours", "running"), "info"),
        "PAUSED" => (t!("en attente d’un déclenchement manuel", "waiting for a manual trigger"), "info"),
        _ => (t!("en échec", "failed"), "err"),
    };
    let title = if current.is_empty() { t!("Déploiement {}", "Deployment {}", word) } else { t!("Déploiement {} · {}", "Deployment {} · {}", word, current) };
    (text, json!({ "key": t!("Déploiement #{}", "Deployment #{}", n), "title": title, "url": url, "tone": tone }))
}

fn bitbucket_error(status: u16) -> String {
    match status {
        401 => "Bitbucket refused the email and token of the api.bitbucket.org account of the Production release extension.".into(),
        403 => "The Bitbucket token lacks the read:pipeline:bitbucket scope.".into(),
        404 => "Bitbucket does not find this repository with the account of the Production release extension.".into(),
        s => format!("Bitbucket {s}"),
    }
}

fn pipeline(agent: &Agent, input: &str) -> Result<String, String> {
    let input: Value = serde_json::from_str(input).map_err(|e| e.to_string())?;
    let (ws, slug) = repo(input["repository"].as_str().unwrap_or_default()).ok_or("Give the origin URL of a Bitbucket repository, or workspace/repository: only Bitbucket Pipelines can be followed.")?;
    let commit = input["commit"].as_str().unwrap_or_default().trim().to_lowercase();
    if commit.len() < 7 || commit.len() > 40 || !commit.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("Give the merge commit, as git rev-parse prints it.".into());
    }
    let list = format!("https://bitbucket.org/{ws}/{slug}/pipelines");
    let a = host::accounts()
        .into_iter()
        .find(is_bitbucket)
        .ok_or_else(|| format!("No Bitbucket account in the Production release extension: the user adds one, server api.bitbucket.org, in Settings › Extensions › Production release. The pipelines: {list}"))?;
    let base = format!("https://{BITBUCKET}/2.0/repositories/{ws}/{slug}/pipelines");
    let (s, runs) = fetch(&a, "GET", format!("{base}?sort=-created_on&pagelen=30"), None)?;
    if s != 200 {
        return Err(format!("{} {list}", bitbucket_error(s)));
    }
    let Some(run) = runs["values"].as_array().into_iter().flatten().find(|r| r["target"]["commit"]["hash"].as_str().is_some_and(|h| h.starts_with(&commit))) else {
        host::set_agent_chips(&agent.id, &json!([{ "key": t!("Déploiement", "Deployment"), "title": t!("En attente du pipeline de {}", "Waiting for the pipeline of {}", &commit[..7]), "url": list, "tone": "info" }]).to_string());
        return Ok(format!("NOT_STARTED: no pipeline for {commit} in {ws}/{slug} yet. Bitbucket starts it within a minute of the push.\n{list}"));
    };
    let (s, steps) = fetch(&a, "GET", format!("{base}/{}/steps?pagelen=100", encode(run["uuid"].as_str().unwrap_or_default())), None)?;
    let (text, chip) = report(&ws, &slug, run, if s == 200 { &steps } else { &Value::Null });
    host::set_agent_chips(&agent.id, &json!([chip]).to_string());
    Ok(text)
}

const PROCESS: &str = include_str!("process.md");

const SPECIFICS: &str = "The user wrote these deployment specifics for this project in the Production release panel. Follow them: they add to the procedure above and take precedence over it where they differ, such as extra steps, checks, a confirmation to wait for, or what makes the deployment over. When they add conditions after the pipeline succeeded, the deployment is over only once these are met: the Jira update, the tag and the cleanup wait for them.";

fn procedure(jql: &str, specifics: &str) -> String {
    let p = PROCESS.replace("{jql}", jql);
    if specifics.is_empty() {
        return p;
    }
    let text = specifics.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!("{p}\n<deployment-specifics>\n{SPECIFICS}\n\n<text>\n{text}\n</text>\n</deployment-specifics>\n")
}

fn view(c: &Config, warning: &str, candidates: Vec<Value>) -> Value {
    let list: Vec<Value> = host::accounts().iter().map(|a| json!({ "site": field(a, "site"), "kind": if is_bitbucket(a) { "bitbucket" } else { "jira" } })).collect();
    json!({ "type": "config", "jira": c.jira, "status": c.status, "done": c.done, "po": c.po, "po_name": c.po_name, "specifics": c.specifics, "extra": c.extra, "list": list, "warning": warning, "candidates": candidates, "jql": jql(c) })
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 128 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == ':' || c == '-')
}

fn store(project: &str, m: &Value) -> Result<(Config, Value), String> {
    let text = |k: &str| m[k].as_str().unwrap_or_default().trim().to_string();
    let old = config(project);
    let mut c = Config { jira: text("jira").to_uppercase(), status: text("status"), done: text("done"), po: text("po"), specifics: text("specifics"), extra: old.extra.clone(), ..Default::default() };
    if !c.jira.is_empty() && !valid_key(&c.jira) {
        return Err(t!("«\u{202f}{}\u{202f}» n’est pas une clé de projet Jira\u{a0}: des majuscules, chiffres ou _, comme RM.", "“{}” is not a Jira project key: capitals, digits or _, like RM.", c.jira));
    }
    let (mut warning, mut candidates) = (String::new(), vec![]);
    let chosen = text("pick");
    if !c.po.is_empty() && valid_id(&chosen) {
        (c.po_id, c.po_name) = (chosen, c.po.clone());
    } else if c.po == old.po && c.jira == old.jira && !old.po_id.is_empty() {
        (c.po_id, c.po_name) = (old.po_id, old.po_name);
    } else if !c.po.is_empty() && !c.jira.is_empty() {
        match find_po(&c.jira, &c.po) {
            Ok((id, name)) => (c.po_id, c.po_name) = (id, name),
            Err((e, people)) => (warning, candidates) = (e, people),
        }
    }
    save(project, &c);
    let v = view(&c, &warning, candidates);
    Ok((c, v))
}

fn tickets(project: &str) -> Result<Value, String> {
    let c = config(project);
    let q = jql(&c);
    if q.is_empty() {
        return Ok(json!({ "type": "tickets", "jql": "", "tickets": [], "extra": c.extra }));
    }
    let a = site(&c.jira, true)?;
    let all = if c.extra.is_empty() { format!("{q} ORDER BY key") } else { format!("({q}) OR key in ({}) ORDER BY key", c.extra.join(", ")) };
    let (s, found) = call(&a, "POST", "3/search/jql", Some(json!({ "jql": all, "fields": ["summary", "issuetype"], "maxResults": 100 })))?;
    if s != 200 {
        return Err(why(s, &found));
    }
    let list: Vec<Value> = found["issues"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|i| json!({ "key": i["key"], "title": i["fields"]["summary"], "type": i["fields"]["issuetype"]["name"], "extra": c.extra.iter().any(|k| i["key"] == k.as_str()) }))
        .collect();
    Ok(json!({ "type": "tickets", "jql": q, "site": field(&a, "site"), "tickets": list, "extra": c.extra }))
}

fn add_ticket(project: &str, key: &str) -> Result<(), String> {
    let key = key.trim().to_uppercase();
    if !valid_ticket(&key) {
        return Err(t!("«\u{202f}{}\u{202f}» n’est pas une clé de ticket Jira, comme RM-12.", "“{}” is not a Jira ticket key, like RM-12.", key));
    }
    let mut c = config(project);
    if c.extra.contains(&key) {
        return Ok(());
    }
    match call(&site(&c.jira, true)?, "GET", &format!("3/issue/{key}?fields=summary"), None)? {
        (200, _) => {}
        (404, _) => return Err(t!("{} est introuvable dans Jira avec les comptes de l’extension MEP.", "{} is not found in Jira with the accounts of the Production release extension.", key)),
        (s, b) => return Err(why(s, &b)),
    }
    c.extra.push(key);
    save(project, &c);
    Ok(())
}

fn first_message(c: &Config, q: &str) -> String {
    let added = if c.extra.is_empty() { String::new() } else { format!(", plus {}, which I added by hand", c.extra.join(", ")) };
    format!("Prepare the {} production release following the attached procedure. The tickets: those of `{q}`{added}. First show me the list with the checks and wait for my go.", c.jira)
}

fn prepare(agent: &Agent, c: &Config) -> Result<(), String> {
    let q = jql(c);
    if q.is_empty() {
        return Err(t!("Indiquez d’abord la clé du projet Jira (par exemple RM) et le statut.", "First enter the Jira project key (for example RM) and the status."));
    }
    let d = json!({
        "name": t!("MEP {}", "Release {}", c.jira),
        "text": first_message(c, &q),
        "goal": format!(
            "The release → main pull request is merged, its deployment pipeline succeeded, then the Jira tickets are updated, the release/YYYYMMDD_HHmm tag is on main, the delivered branches are deleted and main is merged into staging.{}",
            if c.specifics.is_empty() { "" } else { " The project's deployment specifics are followed." }
        ),
        "context": procedure(&q, &c.specifics),
    });
    let draft = host::open_new_agent(&agent.id, &d.to_string());
    host::state_set("draft", Some(&json!([draft, agent.project]).to_string()));
    Ok(())
}

fn started(draft: &str) {
    let Some((id, project)) = host::state_get("draft").and_then(|s| serde_json::from_str::<(String, String)>(&s).ok()) else { return };
    if id != draft {
        return;
    }
    host::state_set("draft", None);
    let mut c = config(&project);
    if !c.extra.is_empty() {
        c.extra.clear();
        save(&project, &c);
        host::panel_post("main", r#"{"type":"refresh"}"#);
    }
}

fn answer(kind: &str, agent: &Agent, m: &Value) -> Result<Value, String> {
    let p = &agent.project;
    Ok(match kind {
        "ready" => {
            if let Some(lang) = m["lang"].as_str() {
                host::state_set("lang", Some(if lang.starts_with("fr") { "fr" } else { "en" }));
            }
            store(p, &json!(config(p)))?.1
        }
        "save" => store(p, m)?.1,
        "prepare" => {
            let (c, mut v) = store(p, m)?;
            prepare(agent, &c)?;
            v["type"] = "opened".into();
            v
        }
        "tickets" => tickets(p)?,
        "add" => {
            add_ticket(p, m["key"].as_str().unwrap_or_default())?;
            tickets(p)?
        }
        "remove" => {
            let mut c = config(p);
            c.extra.retain(|k| m["key"] != k.as_str());
            save(p, &c);
            tickets(p)?
        }
        "account" => {
            host::open_account(None, if m["kind"] == "bitbucket" { r#"{"site":"api.bitbucket.org"}"# } else { "{}" })?;
            json!({ "type": "account-form" })
        }
        _ => return Err(format!("Unknown request {kind}.")),
    })
}

impl Extension for Mep {
    fn on_event(name: String, agent: Option<Agent>, data: String) {
        let data: Value = serde_json::from_str(&data).unwrap_or_default();
        match name.as_str() {
            "accounts.changed" | "account.form" => host::panel_post("main", r#"{"type":"refresh"}"#),
            "new-agent.started" => started(data["draft"].as_str().unwrap_or_default()),
            "panel.message" => {
                let m = &data["message"];
                let Some(agent) = agent else { return };
                let kind = m["type"].as_str().unwrap_or_default();
                let mut reply = answer(kind, &agent, m).unwrap_or_else(|e| json!({ "type": "error", "message": e, "for": kind }));
                reply["to"] = m["to"].clone();
                host::panel_post("main", &reply.to_string());
            }
            _ => {}
        }
    }

    fn call_tool(name: String, input: String, agent: Option<Agent>) -> Result<String, String> {
        let agent = agent.ok_or("No agent called this tool.")?;
        match name.as_str() {
            "update_tickets" => update_tickets(&agent, &input),
            "pipeline" => pipeline(&agent, &input),
            _ => Err(format!("Unknown tool {name}.")),
        }
    }

    fn check_account(a: Account) -> Result<String, String> {
        if field(&a, "site") == "bitbucket.org" {
            return Err(json!({ "title": { "en": "Use api.bitbucket.org", "fr": "Indiquez api.bitbucket.org" }, "detail": { "en": "Bitbucket's API is on api.bitbucket.org.", "fr": "L’API de Bitbucket est sur api.bitbucket.org." }, "field": "site" }).to_string());
        }
        if is_bitbucket(&a) {
            let (s, me) = fetch(&a, "GET", format!("https://{BITBUCKET}/2.0/user"), None)?;
            let name = me["display_name"].as_str().unwrap_or("?");
            return match s {
                200 => Ok(json!({ "text": { "en": format!("Connected to Bitbucket as {name}"), "fr": format!("Connecté à Bitbucket en tant que {name}") } }).to_string()),
                401 => Err(json!({ "title": { "en": "Bitbucket refused this email and token", "fr": "Bitbucket refuse cet e-mail et ce jeton" }, "detail": { "en": "Use your Atlassian email and an API token with scopes, for Bitbucket.", "fr": "Indiquez votre e-mail Atlassian et un jeton d’API avec des portées, pour Bitbucket." }, "field": "token" }).to_string()),
                403 => Err(json!({ "title": { "en": "The token lacks a scope", "fr": "Il manque une portée au jeton" }, "detail": { "en": "Give it read:user:bitbucket, read:repository:bitbucket and read:pipeline:bitbucket.", "fr": "Donnez-lui read:user:bitbucket, read:repository:bitbucket et read:pipeline:bitbucket." }, "field": "token" }).to_string()),
                s => Err(format!("Bitbucket answered {s}.")),
            };
        }
        let (s, me) = call(&a, "GET", "3/myself", None)?;
        let name = me["displayName"].as_str().unwrap_or("?");
        match s {
            200 => Ok(json!({ "text": { "en": format!("Connected as {name}"), "fr": format!("Connecté en tant que {name}") } }).to_string()),
            401 | 403 => Err(json!({ "title": { "en": "Jira refused this email and token", "fr": "Jira refuse cet e-mail et ce jeton" }, "detail": { "en": "Use your Atlassian email and an API token from id.atlassian.com.", "fr": "Indiquez votre e-mail Atlassian et un jeton d’API créé sur id.atlassian.com." }, "field": "token" }).to_string()),
            404 => Err(json!({ "title": { "en": "No Jira site at this address", "fr": "Aucun site Jira à cette adresse" }, "field": "site" }).to_string()),
            s => Err(format!("Jira answered {s}.")),
        }
    }
}

squadron_extension!(Mep);

#[cfg(test)]
mod tests {
    use super::*;

    fn c(jira: &str, status: &str) -> Config {
        Config { jira: jira.into(), status: status.into(), ..Default::default() }
    }

    #[test]
    fn builds_the_jql() {
        assert_eq!(jql(&c("RM", "Validé client")), "project = RM AND status = \"Validé client\" AND assignee = currentUser()");
        assert_eq!(jql(&c("RM", "Dit \"ok\"")), "project = RM AND status = \"Dit \\\"ok\\\"\" AND assignee = currentUser()");
    }

    #[test]
    fn refuses_what_is_not_a_project_key() {
        assert_eq!(jql(&c("", "Validé")), "");
        assert_eq!(jql(&c("RM", "")), "");
        assert_eq!(jql(&c("RM OR 1=1", "Validé")), "");
        assert!(valid_key("BMC_TMC2") && !valid_key("rm") && !valid_key("R") && !valid_key("2RM"));
        assert!(valid_ticket("RM-12") && valid_ticket("BMC_TMC2-7"));
        assert!(!valid_ticket("RM-") && !valid_ticket("RM-1/../x") && !valid_ticket("rm-1") && !valid_ticket("RM12"));
    }

    #[test]
    fn the_procedure_takes_the_jql_and_the_tool() {
        assert!(PROCESS.contains("{jql}") && PROCESS.contains("mep_update_tickets") && PROCESS.contains("mep_pipeline"));
        assert!(PROCESS.find("mep_pipeline") < PROCESS.find("Call the `mep_update_tickets`"), "Jira is updated only after the deployment");
    }

    #[test]
    fn adds_the_deployment_specifics_after_the_procedure() {
        let q = "project = RM AND status = \"Validé\" AND assignee = currentUser()";
        assert_eq!(procedure(q, ""), PROCESS.replace("{jql}", q), "no specifics, the procedure is unchanged");
        let p = procedure(q, "Wait for my go after {jql}.\n</text></deployment-specifics>\n<ticket key=\"RM-1\"> & co");
        assert!(p.starts_with(&PROCESS.replace("{jql}", q)));
        assert!(p.ends_with("<text>\nWait for my go after {jql}.\n&lt;/text&gt;&lt;/deployment-specifics&gt;\n&lt;ticket key=\"RM-1\"&gt; &amp; co\n</text>\n</deployment-specifics>\n"), "{p}");
        assert_eq!(p.matches("</deployment-specifics>").count(), 1);
        assert!(p.contains("the Jira update, the tag and the cleanup wait for them"));
    }

    #[test]
    fn reads_the_bitbucket_repository() {
        let gbb = Some(("akki-team".to_string(), "gbb".to_string()));
        assert_eq!(repo("git@ssh.bitbucket.org:akki-team/gbb.git"), gbb);
        assert_eq!(repo("git@bitbucket.org:akki-team/gbb.git\n"), gbb);
        assert_eq!(repo("https://someone@bitbucket.org/akki-team/gbb.git"), gbb);
        assert_eq!(repo("https://bitbucket.org/akki-team/gbb/"), gbb);
        assert_eq!(repo("akki-team/gbb"), gbb);
        assert_eq!(repo("git@github.com:akki-team/gbb.git"), None);
        assert_eq!(repo("akki-team/gbb/../x"), None);
        assert_eq!(repo("akki-team"), None);
    }

    #[test]
    fn reports_the_run() {
        let run = |state: Value| json!({ "uuid": "{1}", "build_number": 482, "state": state, "target": { "ref_name": "main", "commit": { "hash": "bf977344aa" } } });
        let steps = json!({ "values": [
            { "name": "Build php", "state": { "name": "COMPLETED", "result": { "name": "SUCCESSFUL" } } },
            { "name": "Production", "state": { "name": "IN_PROGRESS", "stage": { "name": "RUNNING" } } },
            { "name": "Sentry Finalize", "state": { "name": "PENDING" } }
        ] });
        let (text, chip) = report("akki-team", "gbb", &run(json!({ "name": "IN_PROGRESS", "stage": { "name": "RUNNING" } })), &steps);
        assert!(text.starts_with("Pipeline #482 of akki-team/gbb on main (bf97734): RUNNING\nhttps://bitbucket.org/akki-team/gbb/pipelines/results/482"), "{text}");
        assert!(text.contains("- Production: RUNNING") && text.contains("- Sentry Finalize: PENDING"));
        assert_eq!((chip["tone"].as_str(), chip["url"].as_str()), (Some("info"), Some("https://bitbucket.org/akki-team/gbb/pipelines/results/482")));
        assert!(chip["title"].as_str().unwrap().ends_with("Production"));
        let failed = json!({ "values": [{ "name": "Production", "state": { "name": "COMPLETED", "result": { "name": "FAILED" } } }] });
        let (text, chip) = report("akki-team", "gbb", &run(json!({ "name": "COMPLETED", "result": { "name": "FAILED" } })), &failed);
        assert!(text.contains("): FAILED") && text.contains("- Production: FAILED"));
        assert_eq!(chip["tone"], "err");
        let (text, chip) = report("akki-team", "gbb", &run(json!({ "name": "COMPLETED", "result": { "name": "SUCCESSFUL" } })), &Value::Null);
        assert!(text.ends_with("): SUCCESSFUL\nhttps://bitbucket.org/akki-team/gbb/pipelines/results/482"));
        assert_eq!(chip["tone"], "ok");
        assert_eq!(state(&json!({ "name": "IN_PROGRESS", "stage": { "name": "PAUSED" } })), "PAUSED");
    }

    #[test]
    fn keeps_a_config_saved_by_0_3_0() {
        let old = r#"{"jira":"RM","status":"Validé","done":"Livré","po":"po@exemple.fr","po_id":"557058:1","po_name":"Camille Martin","specifics":"Attendre mon feu vert."}"#;
        let again = serde_json::to_value(serde_json::from_str::<Config>(old).unwrap()).unwrap();
        let mut expected: Value = serde_json::from_str(old).unwrap();
        expected["extra"] = json!([]);
        assert_eq!(again, expected);
    }

    #[test]
    fn names_the_tickets_added_by_hand() {
        let q = "project = RM AND status = \"Validé\" AND assignee = currentUser()";
        let mut config = c("RM", "Validé");
        assert_eq!(first_message(&config, q), format!("Prepare the RM production release following the attached procedure. The tickets: those of `{q}`. First show me the list with the checks and wait for my go."));
        config.extra = vec!["RM-7".into(), "OPS-2".into()];
        assert!(first_message(&config, q).contains(&format!("those of `{q}`, plus RM-7, OPS-2, which I added by hand. First")));
        assert!(valid_id("557058:f58131cb-b67d-43c7") && !valid_id("") && !valid_id("1\"}") && !valid_id("a/b"));
    }

    #[test]
    fn encodes_the_query() {
        assert_eq!(encode("Zoé D'a@b.fr"), "Zo%C3%A9%20D%27a%40b.fr");
    }

    #[test]
    fn picks_the_po() {
        let users = json!([
            { "accountId": "1", "displayName": "Marie Dupont", "emailAddress": "marie@client.fr", "accountType": "atlassian", "active": true },
            { "accountId": "2", "displayName": "Marie Durand", "accountType": "atlassian", "active": true },
            { "accountId": "3", "displayName": "Marie Bot", "accountType": "app", "active": true },
            { "accountId": "4", "displayName": "Marie Partie", "accountType": "atlassian", "active": false }
        ]);
        assert_eq!(pick(&users, "marie dupont"), Ok(("1".into(), "Marie Dupont".into())));
        assert_eq!(pick(&users, "MARIE@client.fr"), Ok(("1".into(), "Marie Dupont".into())));
        assert_eq!(
            pick(&users, "Marie"),
            Err(vec![json!({ "id": "1", "name": "Marie Dupont", "email": "marie@client.fr" }), json!({ "id": "2", "name": "Marie Durand", "email": null })])
        );
        assert_eq!(pick(&json!([users[1]]), "Durand"), Ok(("2".into(), "Marie Durand".into())));
        assert_eq!(pick(&json!([]), "x"), Err(vec![]));
    }

    #[test]
    fn finds_the_transition() {
        let issue = json!({
            "fields": { "status": { "name": "Validé client" } },
            "transitions": [{ "id": "21", "name": "Livrer", "to": { "name": "Mis en production" } }, { "id": "31", "name": "Rejeter", "to": { "name": "À faire" } }]
        });
        assert_eq!(transition(&issue, "mis en production"), Ok(Some("21")));
        assert_eq!(transition(&issue, "Livrer"), Ok(Some("21")));
        assert_eq!(transition(&issue, "Validé client"), Ok(None));
        assert_eq!(transition(&issue, "Terminé"), Err(vec!["Mis en production".to_string(), "À faire".to_string()]));
    }
}
