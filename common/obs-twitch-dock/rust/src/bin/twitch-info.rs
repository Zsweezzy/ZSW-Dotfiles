//! Twitch stream-info helper for the OBS dock.
//!
//! Every command prints one JSON object per line and ends with
//! `{"event": "done"}`. Port of the old twitch-info.py: Qt's socket stack
//! never completes a connect on this machine, so the dock shells out.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Map, Value};

const SCOPES: &str = "channel:manage:broadcast";
const OAUTH: &str = "https://id.twitch.tv/oauth2";
const API: &str = "https://api.twitch.tv/helix";

type Cfg = Map<String, Value>;

fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs_f64())
        .unwrap_or(0.0)
}

fn emit(value: Value) {
    println!("{value}");
}

fn config_path() -> PathBuf {
    let base = std::env::var("XDG_CONFIG_HOME")
        .ok()
        .filter(|base| !base.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config")
        });
    base.join("obs-studio").join("twitch-info.json")
}

fn load() -> Cfg {
    fs::read_to_string(config_path())
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default()
}

fn store(cfg: &Cfg) {
    let path = config_path();
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let mut tmp = path.clone().into_os_string();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let _ = fs::write(&tmp, serde_json::to_string_pretty(cfg).unwrap_or_default());
    let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
    let _ = fs::rename(&tmp, &path);
}

fn text<'a>(cfg: &'a Cfg, key: &str) -> &'a str {
    cfg.get(key).and_then(Value::as_str).unwrap_or("")
}

fn number(cfg: &Cfg, key: &str) -> f64 {
    cfg.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

fn message(payload: &Value) -> String {
    payload
        .get("message")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| payload.to_string())
}

struct Request<'a> {
    method: &'a str,
    url: &'a str,
    headers: &'a [(&'a str, &'a str)],
    query: &'a [(&'a str, &'a str)],
    json: Option<&'a Value>,
    form: Option<&'a [(&'a str, &'a str)]>,
}

fn prepare<B>(
    mut request: ureq::RequestBuilder<B>,
    headers: &[(&str, &str)],
    query: &[(&str, &str)],
) -> ureq::RequestBuilder<B> {
    for (key, value) in headers {
        request = request.header(*key, *value);
    }
    for (key, value) in query {
        request = request.query(*key, *value);
    }
    request
}

/// HTTP errors are data, not failures: the dock shows Twitch's message.
fn call(agent: &ureq::Agent, request: Request) -> Result<(u16, Value), String> {
    let sent = match request.method {
        "GET" => prepare(agent.get(request.url), request.headers, request.query).call(),
        "POST" => {
            let prepared = prepare(agent.post(request.url), request.headers, request.query);
            match (request.json, request.form) {
                (Some(body), _) => prepared.send_json(body),
                (None, Some(form)) => prepared.send_form(form.iter().copied()),
                (None, None) => prepared.send_empty(),
            }
        }
        "PATCH" => {
            let prepared = prepare(agent.patch(request.url), request.headers, request.query);
            match request.json {
                Some(body) => prepared.send_json(body),
                None => prepared.send_empty(),
            }
        }
        other => return Err(format!("unsupported method {other}")),
    };
    let mut response = sent.map_err(|error| error.to_string())?;
    let status = response.status().as_u16();
    let body = response.body_mut().read_to_string().unwrap_or_default();
    let payload = if body.is_empty() {
        Value::Object(Map::new())
    } else {
        serde_json::from_str(&body).unwrap_or_else(|_| json!({"message": body}))
    };
    Ok((status, payload))
}

fn logged_in(cfg: &Cfg) -> bool {
    !text(cfg, "access_token").is_empty() && number(cfg, "expires_at") > now() + 30.0
}

fn channel(agent: &ureq::Agent, cfg: &Cfg) -> Result<Value, String> {
    let auth = format!("Bearer {}", text(cfg, "access_token"));
    let headers = [
        ("Client-Id", text(cfg, "client_id")),
        ("Authorization", auth.as_str()),
    ];
    let (status, payload) = call(
        agent,
        Request {
            method: "GET",
            url: &format!("{API}/channels"),
            headers: &headers,
            query: &[("broadcaster_id", text(cfg, "user_id"))],
            json: None,
            form: None,
        },
    )?;
    if status != 200 {
        return Err(message(&payload));
    }
    payload
        .get("data")
        .and_then(Value::as_array)
        .and_then(|data| data.first())
        .cloned()
        .ok_or_else(|| "no channel data returned".to_string())
}

fn cmd_state(agent: &ureq::Agent) -> Result<(), String> {
    let cfg = load();
    if text(&cfg, "client_id").is_empty() {
        emit(json!({"event": "need_client"}));
        return Ok(());
    }
    if !logged_in(&cfg) {
        emit(json!({"event": "need_login"}));
        return Ok(());
    }
    let info = channel(agent, &cfg)?;
    emit(json!({
        "event": "state",
        "login": text(&cfg, "login"),
        "title": info.get("title").and_then(Value::as_str).unwrap_or(""),
        "category": info.get("game_name").and_then(Value::as_str).unwrap_or(""),
        "tags": info.get("tags").cloned().unwrap_or_else(|| json!([])),
    }));
    Ok(())
}

fn cmd_set_client(agent: &ureq::Agent, client_id: &str) -> Result<(), String> {
    let mut cfg = load();
    if text(&cfg, "client_id") != client_id {
        for key in ["access_token", "expires_at", "user_id", "login"] {
            cfg.remove(key);
        }
    }
    cfg.insert("client_id".into(), json!(client_id));
    store(&cfg);
    cmd_state(agent)
}

fn cmd_login(agent: &ureq::Agent) -> Result<(), String> {
    let mut cfg = load();
    let client_id = text(&cfg, "client_id").to_string();
    if client_id.is_empty() {
        emit(json!({"event": "need_client"}));
        return Ok(());
    }

    let (status, device) = call(
        agent,
        Request {
            method: "POST",
            url: &format!("{OAUTH}/device"),
            headers: &[],
            query: &[],
            json: None,
            form: Some(&[("client_id", client_id.as_str()), ("scopes", SCOPES)]),
        },
    )?;
    if status != 200 {
        emit(json!({"event": "error", "message": message(&device)}));
        return Ok(());
    }

    emit(json!({
        "event": "code",
        "user_code": device.get("user_code").cloned().unwrap_or(json!("")),
        "verification_uri": device
            .get("verification_uri")
            .and_then(Value::as_str)
            .unwrap_or("https://www.twitch.tv/activate"),
    }));

    let mut interval = device
        .get("interval")
        .and_then(Value::as_f64)
        .unwrap_or(5.0)
        .max(1.0);
    let deadline = now() + device.get("expires_in").and_then(Value::as_f64).unwrap_or(1800.0);
    let device_code = device
        .get("device_code")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    while now() < deadline {
        std::thread::sleep(Duration::from_secs_f64(interval));
        let form = [
            ("client_id", client_id.as_str()),
            ("scopes", SCOPES),
            ("device_code", device_code.as_str()),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
        ];
        let (status, token) = call(
            agent,
            Request {
                method: "POST",
                url: &format!("{OAUTH}/token"),
                headers: &[],
                query: &[],
                json: None,
                form: Some(&form),
            },
        )?;

        if status == 200 {
            cfg.insert("access_token".into(), token.get("access_token").cloned().unwrap_or(json!("")));
            cfg.insert(
                "expires_at".into(),
                json!(now() + token.get("expires_in").and_then(Value::as_f64).unwrap_or(0.0)),
            );
            cfg.insert(
                "refresh_token".into(),
                token.get("refresh_token").cloned().unwrap_or(json!("")),
            );
            let auth = format!("Bearer {}", text(&cfg, "access_token"));
            let headers = [
                ("Client-Id", client_id.as_str()),
                ("Authorization", auth.as_str()),
            ];
            let (status, users) = call(
                agent,
                Request {
                    method: "GET",
                    url: &format!("{API}/users"),
                    headers: &headers,
                    query: &[],
                    json: None,
                    form: None,
                },
            )?;
            let first = users
                .get("data")
                .and_then(Value::as_array)
                .and_then(|data| data.first());
            if status != 200 || first.is_none() {
                emit(json!({"event": "error", "message": message(&users)}));
                return Ok(());
            }
            let first = first.unwrap();
            cfg.insert("user_id".into(), first.get("id").cloned().unwrap_or(json!("")));
            cfg.insert(
                "login".into(),
                first.get("display_name").cloned().unwrap_or(json!("")),
            );
            store(&cfg);
            return cmd_state(agent);
        }

        let hint = message(&token).to_lowercase();
        if hint.contains("slow_down") {
            interval += 5.0;
        } else if hint.contains("authorization_pending") {
            continue;
        } else if hint.contains("expired") || hint.contains("invalid") {
            break;
        } else {
            emit(json!({"event": "error", "message": message(&token)}));
            return Ok(());
        }
    }

    emit(json!({"event": "error", "message": "login timed out"}));
    Ok(())
}

fn resolve_category(
    agent: &ureq::Agent,
    cfg: &Cfg,
    wanted: &str,
    current: &Value,
) -> Result<Option<String>, String> {
    let wanted = wanted.trim();
    if wanted.is_empty() {
        return Ok(None);
    }
    let game_name = current.get("game_name").and_then(Value::as_str).unwrap_or("");
    if wanted.to_lowercase() == game_name.to_lowercase() {
        return Ok(Some(
            current.get("game_id").and_then(Value::as_str).unwrap_or("").to_string(),
        ));
    }

    let auth = format!("Bearer {}", text(cfg, "access_token"));
    let headers = [
        ("Client-Id", text(cfg, "client_id")),
        ("Authorization", auth.as_str()),
    ];
    let (status, payload) = call(
        agent,
        Request {
            method: "GET",
            url: &format!("{API}/search/categories"),
            headers: &headers,
            query: &[("first", "10"), ("query", wanted)],
            json: None,
            form: None,
        },
    )?;
    if status != 200 {
        return Err(message(&payload));
    }
    let games = payload
        .get("data")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for game in &games {
        let name = game.get("name").and_then(Value::as_str).unwrap_or("");
        if name.to_lowercase() == wanted.to_lowercase() {
            return Ok(game.get("id").and_then(Value::as_str).map(str::to_string));
        }
    }
    if games.is_empty() {
        return Err(format!("no Twitch category matches \"{wanted}\""));
    }
    Ok(games[0].get("id").and_then(Value::as_str).map(str::to_string))
}

fn parse_tags(raw: &str) -> Result<Vec<String>, String> {
    let tags: Vec<String> = raw
        .split(',')
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
        .map(str::to_string)
        .collect();
    if tags.len() > 10 {
        return Err("Twitch allows at most 10 tags".into());
    }
    for tag in &tags {
        if tag.chars().count() > 25 {
            return Err(format!("tag \"{tag}\" is longer than 25 characters"));
        }
        if tag.contains(' ') {
            return Err(format!("tag \"{tag}\" contains a space"));
        }
    }
    Ok(tags)
}

fn cmd_save(
    agent: &ureq::Agent,
    title: Option<&str>,
    category: Option<&str>,
    tags: Option<&str>,
) -> Result<(), String> {
    let cfg = load();
    if text(&cfg, "client_id").is_empty() {
        emit(json!({"event": "need_client"}));
        return Ok(());
    }
    if !logged_in(&cfg) {
        emit(json!({"event": "need_login"}));
        return Ok(());
    }

    let current = channel(agent, &cfg)?;
    let mut body = Map::new();
    if let Some(title) = title {
        let title = title.trim();
        if title.is_empty() {
            return Err("the title cannot be empty".into());
        }
        body.insert("title".into(), json!(title));
    }
    if let Some(category) = category {
        if let Some(game_id) = resolve_category(agent, &cfg, category, &current)? {
            body.insert("game_id".into(), json!(game_id));
        }
    }
    if let Some(tags) = tags {
        body.insert("tags".into(), json!(parse_tags(tags)?));
    }

    if body.is_empty() {
        return cmd_state(agent);
    }

    let auth = format!("Bearer {}", text(&cfg, "access_token"));
    let headers = [
        ("Client-Id", text(&cfg, "client_id")),
        ("Authorization", auth.as_str()),
    ];
    let (status, payload) = call(
        agent,
        Request {
            method: "PATCH",
            url: &format!("{API}/channels"),
            headers: &headers,
            query: &[("broadcaster_id", text(&cfg, "user_id"))],
            json: Some(&Value::Object(body)),
            form: None,
        },
    )?;
    if status != 200 && status != 204 {
        return Err(message(&payload));
    }
    cmd_state(agent)
}

fn option<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let index = args.iter().position(|arg| arg == name)?;
    args.get(index + 1).map(String::as_str)
}

fn main() -> ExitCode {
    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(25)))
        .build()
        .new_agent();

    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = args.first().map(String::as_str).unwrap_or("state");
    let result = match command {
        "state" => cmd_state(&agent),
        "set-client" => cmd_set_client(&agent, option(&args, "--id").unwrap_or("")),
        "login" => cmd_login(&agent),
        "save" => cmd_save(
            &agent,
            option(&args, "--title"),
            option(&args, "--category"),
            option(&args, "--tags"),
        ),
        other => {
            emit(json!({"event": "error", "message": format!("unknown command {other}")}));
            Ok(())
        }
    };
    if let Err(error) = result {
        emit(json!({"event": "error", "message": error}));
    }
    emit(json!({"event": "done"}));
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_are_trimmed_and_bounded() {
        assert_eq!(
            parse_tags(" speedrun, , English ").unwrap(),
            vec!["speedrun".to_string(), "English".to_string()]
        );
        assert!(parse_tags("a,b,c,d,e,f,g,h,i,j,k").is_err());
        assert!(parse_tags("has space").is_err());
        assert!(parse_tags(&"x".repeat(26)).is_err());
        assert!(parse_tags(&"x".repeat(25)).is_ok());
    }

    #[test]
    fn message_prefers_the_twitch_field_then_falls_back_to_json() {
        assert_eq!(message(&json!({"message": "nope"})), "nope");
        assert_eq!(message(&json!({"status": 401})), "{\"status\":401}");
    }

    #[test]
    fn option_reads_the_value_after_a_flag() {
        let args: Vec<String> = ["save", "--title", "hi", "--tags", "a,b"]
            .iter()
            .map(|arg| arg.to_string())
            .collect();
        assert_eq!(option(&args, "--title"), Some("hi"));
        assert_eq!(option(&args, "--tags"), Some("a,b"));
        assert_eq!(option(&args, "--missing"), None);
    }
}
