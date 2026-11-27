use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use squadron_extension_api::{Account, Agent, Extension, Request, host, squadron_extension};

struct Mep;

fn en() -> bool {
    host::state_get("lang").as_deref() == Some("en")
}

macro_rules! t {
    ($fr:literal, $en:literal $(, $a:expr)*) => {
        if en() { format!($en $(, $a)*) } else { format!($fr $(, $a)*) }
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

fn call(a: &Account, method: &str, path: &str, body: Option<Value>) -> Result<(u16, Value), String> {
    let r = host::fetch(&Request {
        method: method.into(),
        url: format!("https://{}/rest/api/{path}", field(a, "site")),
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

fn site(jira: &str) -> Result<Account, String> {
    let accounts = host::accounts();
    if accounts.is_empty() {
        return Err(t!(
            "Aucun compte Jira dans l’extension MEP\u{a0}: ajoutez le vôtre dans Réglages › Extensions › MEP.",
            "No Jira account in the Production release extension: add yours in Settings › Extensions › Production release."
        ));
    }
    accounts
        .into_iter()
        .find(|a| matches!(call(a, "GET", &format!("3/project/{jira}"), None), Ok((200, _))))
        .ok_or_else(|| t!("Le projet Jira {} est introuvable avec les comptes de l’extension MEP.", "Jira project {} not found with the accounts of the Production release extension.", jira))
}

fn pick(users: &Value, q: &str) -> Result<(String, String), Vec<String>> {
    let users: Vec<&Value> = users.as_array().into_iter().flatten().filter(|u| u["active"].as_bool() != Some(false) && u["accountType"].as_str().unwrap_or("atlassian") == "atlassian").collect();
    let found = match users.iter().find(|u| same(&u["displayName"], q) || same(&u["emailAddress"], q)) {
        Some(u) => *u,
        None if users.len() == 1 => users[0],
        None => return Err(users.iter().filter_map(|u| u["displayName"].as_str().map(String::from)).collect()),
    };
    Ok((found["accountId"].as_str().unwrap_or_default().into(), found["displayName"].as_str().unwrap_or_default().into()))
}

fn find_po(jira: &str, q: &str) -> Result<(String, String), String> {
    let a = site(jira)?;
    let (s, users) = call(&a, "GET", &format!("3/user/assignable/search?project={jira}&query={}&maxResults=20", encode(q)), None)?;
    if s != 200 {
        return Err(why(s, &users));
    }
    pick(&users, q).map_err(|names| {
        if names.is_empty() {
            t!("Personne d’assignable dans {} ne correspond à «\u{202f}{}\u{202f}».", "Nobody assignable in {} matches “{}”.", jira, q)
        } else {
            t!("Plusieurs personnes correspondent à «\u{202f}{}\u{202f}»\u{a0}: {}. Indiquez le nom complet ou l’e-mail.", "Several people match “{}”: {}. Enter the full name or the e-mail.", q, names.join(", "))
        }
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
    let a = site(&c.jira)?;
    Ok(keys.iter().map(|k| format!("{k}: {}", update(&a, k, comment, &c).join("; "))).collect::<Vec<_>>().join("\n"))
}

const PROCESS: &str = include_str!("process.md");

fn view(c: &Config, warning: &str) -> Value {
    json!({ "type": "config", "jira": c.jira, "status": c.status, "done": c.done, "po": c.po, "po_name": c.po_name, "accounts": host::accounts().len(), "warning": warning, "jql": jql(c) })
}

fn store(project: &str, m: &Value) -> Result<(Config, String), String> {
    let text = |k: &str| m[k].as_str().unwrap_or_default().trim().to_string();
    let old = config(project);
    let mut c = Config { jira: text("jira").to_uppercase(), status: text("status"), done: text("done"), po: text("po"), ..Default::default() };
    if !c.jira.is_empty() && !valid_key(&c.jira) {
        return Err(t!("«\u{202f}{}\u{202f}» n’est pas une clé de projet Jira\u{a0}: des majuscules, chiffres ou _, comme RM.", "“{}” is not a Jira project key: capitals, digits or _, like RM.", c.jira));
    }
    let mut warning = String::new();
    if c.po == old.po && c.jira == old.jira && !old.po_id.is_empty() {
        (c.po_id, c.po_name) = (old.po_id, old.po_name);
    } else if !c.po.is_empty() && !c.jira.is_empty() {
        match find_po(&c.jira, &c.po) {
            Ok((id, name)) => (c.po_id, c.po_name) = (id, name),
            Err(e) => warning = e,
        }
    }
    save(project, &c);
    Ok((c, warning))
}

fn prepare(agent: &Agent, c: &Config) -> Result<(), String> {
    let q = jql(c);
    if q.is_empty() {
        return Err(t!("Indiquez d’abord la clé du projet Jira (par exemple RM) et le statut.", "First enter the Jira project key (for example RM) and the status."));
    }
    let d = json!({
        "name": t!("MEP {}", "Release {}", c.jira),
        "text": t!(
            "Prépare la MEP de {} en suivant la procédure jointe. Les tickets\u{a0}: `{}`. Montre-moi d’abord la liste avec les vérifications et attends mon feu vert.",
            "Prepare the {} production release following the attached procedure. The tickets: `{}`. First show me the list with the checks and wait for my go.",
            c.jira,
            q
        ),
        "goal": t!(
            "La PR release → main est mergée, les tickets Jira sont mis à jour, le tag release/AAAAMMJJ_HHmm est posé sur main, les branches livrées sont supprimées et main est mergée dans staging.",
            "The release → main pull request is merged, the Jira tickets are updated, the release/YYYYMMDD_HHmm tag is on main, the delivered branches are deleted and main is merged into staging."
        ),
        "context": PROCESS.replace("{jql}", &q),
    });
    host::open_new_agent(&agent.id, &d.to_string());
    Ok(())
}

fn answer(kind: &str, agent: &Agent, m: &Value) -> Result<Value, String> {
    Ok(match kind {
        "ready" => {
            if let Some(lang) = m["lang"].as_str() {
                host::state_set("lang", Some(if lang.starts_with("fr") { "fr" } else { "en" }));
            }
            let (c, w) = store(&agent.project, &json!(config(&agent.project)))?;
            view(&c, &w)
        }
        "save" => {
            let (c, w) = store(&agent.project, m)?;
            view(&c, &w)
        }
        "prepare" => {
            let (c, w) = store(&agent.project, m)?;
            prepare(agent, &c)?;
            let mut v = view(&c, &w);
            v["type"] = "opened".into();
            v
        }
        _ => return Err(format!("Unknown request {kind}.")),
    })
}

impl Extension for Mep {
    fn on_event(name: String, agent: Option<Agent>, data: String) {
        if name != "panel.message" {
            return;
        }
        let data: Value = serde_json::from_str(&data).unwrap_or_default();
        let m = &data["message"];
        let Some(agent) = agent else { return };
        let kind = m["type"].as_str().unwrap_or_default();
        let mut reply = answer(kind, &agent, m).unwrap_or_else(|e| json!({ "type": "error", "message": e }));
        reply["to"] = m["to"].clone();
        host::panel_post("main", &reply.to_string());
    }

    fn call_tool(name: String, input: String, agent: Option<Agent>) -> Result<String, String> {
        let agent = agent.ok_or("No agent called this tool.")?;
        match name.as_str() {
            "update_tickets" => update_tickets(&agent, &input),
            _ => Err(format!("Unknown tool {name}.")),
        }
    }

    fn check_account(a: Account) -> Result<String, String> {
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
        assert!(PROCESS.contains("{jql}") && PROCESS.contains("mep_update_tickets"));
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
        assert_eq!(pick(&users, "Marie"), Err(vec!["Marie Dupont".to_string(), "Marie Durand".to_string()]));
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
