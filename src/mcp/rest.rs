//! The REST API (Settings › Assistants MCP › REST API): the assistants' tools over HTTP, for
//! scripts and programs on this computer. Off unless the user turns it on.
//!
//! It answers on `127.0.0.1` alone, and only to who has the key, which the user makes in
//! Settings: other programs and other users of the computer can reach the port. A web page
//! can too, so a request from one (it has an `Origin`) is refused, and so is one that names
//! another host (a domain made to point here).
//!
//! What it may do is what each account's level allows (`access`), by the same tools
//! (`tools`): each call checks its level, is counted against the account's limits and is in
//! the activity log as `CLIENT`. Sending asks the user in HiTechCloud Mail, as for an
//! assistant.
//!
//! One request a connection: no pipelining to get wrong, and nothing kept open.

use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::Duration;

use rmcp::Json;
use rmcp::handler::server::wrapper::Parameters;
use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::watch;

use super::access::{self, Level};
use super::tools::{Tools, within_limit};
use super::write;

/// Whose calls these are, in the activity log and as the writer of its drafts.
pub const CLIENT: &str = "REST API";
/// The port on `127.0.0.1`. Not one a well-known program takes.
pub const PORT: u16 = 47823;

/// How long a request has to arrive whole.
const ARRIVES: Duration = Duration::from_secs(15);
const MOST_HEAD: usize = 16 * 1024;
/// A draft with ten text files of 1 MB, escaped in JSON.
const MOST_BODY: usize = 24 * 1024 * 1024;
/// Requests answered at once: a send waits for the user meanwhile.
const MOST_AT_ONCE: usize = 16;

const DRAFT_NOTE: &str =
    "Saved in Drafts. Nothing is sent until the user says yes in HiTechCloud Mail.";

/// Told when the user changes the API in Settings.
static CHANGED: LazyLock<watch::Sender<()>> = LazyLock::new(|| watch::channel(()).0);
/// Why it isn't answering though it is on.
static PROBLEM: Mutex<Option<String>> = Mutex::new(None);

/// The record's `api` was changed: starts or stops answering.
pub fn changed() {
    CHANGED.send_replace(());
}

/// Why the API isn't answering though it is on, for Settings.
pub fn problem() -> Option<String> {
    PROBLEM
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

fn set_problem(problem: Option<String>) {
    *PROBLEM.lock().unwrap_or_else(PoisonError::into_inner) = problem;
}

/// A new key, to show once, and what the record keeps of it.
pub fn new_key() -> anyhow::Result<(String, String)> {
    use base64::Engine as _;
    let mut random = [0u8; 32];
    getrandom::fill(&mut random).map_err(|e| anyhow::anyhow!("no random numbers: {e}"))?;
    let key = format!(
        "htcm_{}",
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(random)
    );
    let kept = hashed(&key);
    Ok((key, kept))
}

fn hashed(key: &str) -> String {
    Sha256::digest(key.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Answers while the API is on, until the assistants' server stops.
pub async fn serve(mut stopped: watch::Receiver<bool>) {
    let mut changed = CHANGED.subscribe();
    let at_once = Arc::new(tokio::sync::Semaphore::new(MOST_AT_ONCE));
    loop {
        changed.mark_unchanged();
        let listener = match access::loaded() {
            Some(access) if access.api.on => {
                match TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, PORT)).await {
                    Ok(listener) => {
                        set_problem(None);
                        Some(listener)
                    }
                    Err(error) => {
                        eprintln!("hitechcloud-mail: REST API: {error}");
                        set_problem(Some(error.to_string()));
                        None
                    }
                }
            }
            _ => {
                set_problem(None);
                None
            }
        };
        loop {
            tokio::select! {
                _ = stopped.changed() => return,
                _ = changed.changed() => break,
                accepted = accept(listener.as_ref()) => {
                    let Ok(stream) = accepted else {
                        tokio::time::sleep(Duration::from_millis(200)).await;
                        continue;
                    };
                    // Full: refused by hanging up, as a listener's own queue does.
                    let Ok(turn) = at_once.clone().try_acquire_owned() else {
                        continue;
                    };
                    tokio::spawn(async move {
                        let _turn = turn;
                        let _ = one_request(stream).await;
                    });
                }
            }
        }
    }
}

/// The next connection; waits for ever when the API is off.
async fn accept(listener: Option<&TcpListener>) -> std::io::Result<tokio::net::TcpStream> {
    match listener {
        Some(listener) => listener.accept().await.map(|(stream, _)| stream),
        None => std::future::pending().await,
    }
}

/// A request read whole.
#[derive(Debug, Default)]
struct Request {
    method: String,
    /// The path and query, as asked.
    target: String,
    host: Option<String>,
    origin: bool,
    authorization: Option<String>,
    body: Vec<u8>,
}

/// An answer to write.
#[derive(Debug)]
struct Answer {
    status: u16,
    kind: String,
    /// The file's name, for one to save.
    file: Option<String>,
    body: Vec<u8>,
}

impl Answer {
    fn json(status: u16, value: &impl Serialize) -> Self {
        Answer {
            status,
            kind: "application/json".into(),
            file: None,
            body: serde_json::to_vec(value).unwrap_or_default(),
        }
    }

    fn refused(status: u16, why: impl Into<String>) -> Self {
        Self::json(status, &json!({ "error": why.into() }))
    }
}

/// Reads a request, answers it and hangs up.
async fn one_request<S: AsyncRead + AsyncWrite + Unpin>(mut stream: S) -> std::io::Result<()> {
    let answer = match tokio::time::timeout(ARRIVES, read(&mut stream)).await {
        Ok(Ok(request)) => answer(request).await,
        Ok(Err(refused)) => refused,
        Err(_) => Answer::refused(408, "the request took too long to arrive"),
    };
    let reason = match answer.status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        408 => "Request Timeout",
        409 => "Conflict",
        413 => "Content Too Large",
        422 => "Unprocessable Content",
        429 => "Too Many Requests",
        _ => "Not Implemented",
    };
    let mut head = format!(
        "HTTP/1.1 {} {reason}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\
         Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n",
        answer.status,
        answer.kind,
        answer.body.len()
    );
    if answer.status == 401 {
        head.push_str("WWW-Authenticate: Bearer\r\n");
    }
    if let Some(name) = &answer.file {
        head.push_str(&format!(
            "Content-Disposition: attachment; filename*=UTF-8''{}\r\n",
            encoded(name)
        ));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes()).await?;
    stream.write_all(&answer.body).await?;
    stream.shutdown().await
}

/// The request, or what to answer when there is none to read.
async fn read<S: AsyncRead + Unpin>(stream: &mut S) -> Result<Request, Answer> {
    let bad = |why: &str| Answer::refused(400, why);
    let mut bytes = Vec::new();
    let mut part = [0u8; 8 * 1024];
    let (mut request, starts, length) = loop {
        let got = stream
            .read(&mut part)
            .await
            .map_err(|_| bad("the request was cut off"))?;
        if got == 0 {
            return Err(bad("the request was cut off"));
        }
        bytes.extend_from_slice(&part[..got]);
        let mut headers = [httparse::EMPTY_HEADER; 64];
        let mut parsed = httparse::Request::new(&mut headers);
        match parsed.parse(&bytes) {
            Ok(httparse::Status::Complete(starts)) => {
                let (request, length) = head_of(&parsed)?;
                break (request, starts, length);
            }
            Ok(httparse::Status::Partial) if bytes.len() <= MOST_HEAD => {}
            Ok(httparse::Status::Partial) => return Err(bad("the headers are too long")),
            Err(_) => return Err(bad("not an HTTP request")),
        }
    };
    let mut body = bytes.split_off(starts);
    while body.len() < length {
        let got = stream
            .read(&mut part)
            .await
            .map_err(|_| bad("the request was cut off"))?;
        if got == 0 {
            return Err(bad("the request was cut off"));
        }
        body.extend_from_slice(&part[..got]);
    }
    body.truncate(length);
    request.body = body;
    Ok(request)
}

/// What the headers say, and how long the body is.
fn head_of(parsed: &httparse::Request) -> Result<(Request, usize), Answer> {
    let mut request = Request {
        method: parsed.method.unwrap_or_default().into(),
        target: parsed.path.unwrap_or_default().into(),
        ..Request::default()
    };
    let mut length = None;
    for header in parsed.headers.iter() {
        let value = String::from_utf8_lossy(header.value).trim().to_string();
        match header.name.to_ascii_lowercase().as_str() {
            "host" => request.host = Some(value),
            "origin" => request.origin = true,
            "authorization" => request.authorization = Some(value),
            "transfer-encoding" => {
                return Err(Answer::refused(
                    501,
                    "send the body whole, with a Content-Length",
                ));
            }
            "content-length" => match value.parse::<usize>() {
                Ok(n) if length.is_none_or(|before| before == n) => length = Some(n),
                _ => return Err(Answer::refused(400, "not a Content-Length")),
            },
            _ => {}
        }
    }
    let length = length.unwrap_or(0);
    if length > MOST_BODY {
        return Err(Answer::refused(413, "the request is too large"));
    }
    Ok((request, length))
}

/// Whether the request may be answered at all, before what it asks is looked at.
fn let_in(request: &Request) -> Result<(), Answer> {
    if request.origin {
        return Err(Answer::refused(403, "not for web pages"));
    }
    let here = [format!("127.0.0.1:{PORT}"), format!("localhost:{PORT}")];
    if !request
        .host
        .as_ref()
        .is_some_and(|host| here.iter().any(|one| host.eq_ignore_ascii_case(one)))
    {
        return Err(Answer::refused(403, format!("ask {}", here[0])));
    }
    let api = access::loaded().unwrap_or_default().api;
    let key = request
        .authorization
        .as_deref()
        .and_then(|value| value.split_once(' '))
        .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
        .map(|(_, key)| key.trim());
    // Hashes compared, so how long it takes tells nothing of the key.
    if access::turned_on()
        && api.on
        && !api.key.is_empty()
        && key.is_some_and(|key| hashed(key) == api.key)
    {
        return Ok(());
    }
    Err(Answer::refused(
        401,
        "give the key from HiTechCloud Mail › Settings › Assistants MCP › REST API, as Authorization: Bearer <key>",
    ))
}

async fn answer(request: Request) -> Answer {
    if let Err(refused) = let_in(&request) {
        return refused;
    }
    match routed(&request).await {
        Ok(answer) | Err(answer) => answer,
    }
}

/// An endpoint, as `GET /v1/openapi.json` describes it.
struct Endpoint {
    method: &'static str,
    path: &'static str,
    /// The account's level it needs.
    level: Level,
    summary: &'static str,
    /// Query parameters and their JSON types.
    query: &'static [(&'static str, &'static str, bool)],
    body: Option<fn() -> Value>,
}

const fn get(
    path: &'static str,
    summary: &'static str,
    query: &'static [(&'static str, &'static str, bool)],
) -> Endpoint {
    Endpoint {
        method: "get",
        path,
        level: Level::Read,
        summary,
        query,
        body: None,
    }
}

const fn change(
    method: &'static str,
    path: &'static str,
    level: Level,
    summary: &'static str,
    body: Option<fn() -> Value>,
) -> Endpoint {
    Endpoint {
        method,
        path,
        level,
        summary,
        query: &[],
        body,
    }
}

const ENDPOINTS: &[Endpoint] = &[
    get(
        "/v1/accounts",
        "The accounts the API may use, and what each allows.",
        &[],
    ),
    get(
        "/v1/accounts/{account}/mailboxes",
        "An account's mailboxes, labels, folders and tags.",
        &[],
    ),
    get(
        "/v1/accounts/{account}/threads",
        "A page of a mailbox's threads, newest first.",
        &[
            ("mailbox", "string", false),
            ("limit", "integer", false),
            ("cursor", "string", false),
        ],
    ),
    get(
        "/v1/accounts/{account}/threads/{thread_id}",
        "A thread's messages as plain text, oldest first.",
        &[
            ("include_quoted", "boolean", false),
            ("max_chars", "integer", false),
        ],
    ),
    get(
        "/v1/accounts/{account}/threads/{thread_id}/attachments",
        "The files of a thread's messages: names, types and sizes.",
        &[],
    ),
    get(
        "/v1/accounts/{account}/threads/{thread_id}/messages/{message_id}/attachments/{attachment_id}",
        "A file's content (up to 50 MB).",
        &[],
    ),
    get(
        "/v1/search",
        "Searches one account, or every account that allows it, with Gmail's operators.",
        &[
            ("query", "string", true),
            ("account", "string", false),
            ("limit", "integer", false),
        ],
    ),
    get(
        "/v1/accounts/{account}/filters",
        "The account's filters.",
        &[],
    ),
    change(
        "post",
        "/v1/accounts/{account}/threads/change",
        Level::Triage,
        "Archives, trashes, stars or marks threads read or unread, or undoes that.",
        Some(schema::<write::ChangeIn>),
    ),
    change(
        "post",
        "/v1/accounts/{account}/threads/label",
        Level::Triage,
        "Adds one of the account's labels to threads, or removes it.",
        Some(schema::<write::LabelIn>),
    ),
    change(
        "post",
        "/v1/accounts/{account}/threads/snooze",
        Level::Triage,
        "Snoozes threads until a time, or cancels their snooze.",
        Some(schema::<super::show::SnoozeIn>),
    ),
    change(
        "post",
        "/v1/accounts/{account}/threads/{thread_id}/messages/change",
        Level::Triage,
        "Trashes, stars or marks single messages of a thread, or undoes that.",
        Some(schema::<write::MessagesChangeIn>),
    ),
    change(
        "post",
        "/v1/accounts/{account}/drafts",
        Level::Drafts,
        "Writes a draft: a new message, a reply, a reply to all or a forward.",
        Some(schema::<write::CreateIn>),
    ),
    change(
        "get",
        "/v1/accounts/{account}/drafts/{draft_id}",
        Level::Drafts,
        "A draft the API wrote, as it is now.",
        None,
    ),
    change(
        "patch",
        "/v1/accounts/{account}/drafts/{draft_id}",
        Level::Drafts,
        "Changes a draft the API wrote: the fields given, and its files.",
        Some(schema::<write::UpdateIn>),
    ),
    change(
        "delete",
        "/v1/accounts/{account}/drafts/{draft_id}",
        Level::Drafts,
        "Deletes a draft the API wrote.",
        None,
    ),
    change(
        "post",
        "/v1/accounts/{account}/drafts/{draft_id}/send",
        Level::Send,
        "Asks the user in HiTechCloud Mail to send a draft the API wrote, and waits up to 5 minutes for the answer.",
        None,
    ),
];

/// The endpoint of a request, and what its path names.
fn found<'a>(method: &str, path: &[String]) -> Option<(&'a Endpoint, Map<String, Value>)> {
    ENDPOINTS.iter().find_map(|endpoint| {
        if !endpoint.method.eq_ignore_ascii_case(method) {
            return None;
        }
        let parts: Vec<&str> = endpoint.path[1..].split('/').collect();
        if parts.len() != path.len() {
            return None;
        }
        let mut named = Map::new();
        for (part, given) in parts.iter().zip(path) {
            match part.strip_prefix('{').and_then(|p| p.strip_suffix('}')) {
                Some(name) => {
                    named.insert(name.into(), given.clone().into());
                }
                None if part == given => {}
                None => return None,
            }
        }
        Some((endpoint, named))
    })
}

async fn routed(request: &Request) -> Result<Answer, Answer> {
    let (path, query) = request
        .target
        .split_once('?')
        .unwrap_or((&request.target, ""));
    if request.method == "GET" && path == "/v1/openapi.json" {
        return Ok(Answer::json(200, &openapi()));
    }
    let path: Option<Vec<String>> = path
        .strip_prefix('/')
        .map(|path| path.split('/').map(decoded).collect())
        .unwrap_or_default();
    let Some((endpoint, named)) = path.and_then(|path| found(&request.method, &path)) else {
        return Err(Answer::refused(
            404,
            "no such endpoint: GET /v1/openapi.json lists them",
        ));
    };
    let mut input = if endpoint.body.is_some() {
        match serde_json::from_slice(&request.body) {
            Ok(Value::Object(body)) => body,
            _ => return Err(Answer::refused(400, "the body must be a JSON object")),
        }
    } else {
        asked(endpoint, query)?
    };
    // What the path names is what counts, whatever the body says.
    input.extend(named);
    let tools = Tools::plain(CLIENT);
    match (endpoint.method, endpoint.path) {
        ("get", "/v1/accounts") => said(tools.list_accounts().await),
        ("get", "/v1/accounts/{account}/mailboxes") => {
            said(tools.list_mailboxes(given(input)?).await)
        }
        ("get", "/v1/accounts/{account}/threads") => said(tools.list_threads(given(input)?).await),
        ("get", "/v1/accounts/{account}/threads/{thread_id}") => {
            said(tools.read_thread(given(input)?).await)
        }
        ("get", "/v1/accounts/{account}/threads/{thread_id}/attachments") => {
            said(tools.list_attachments(given(input)?).await)
        }
        ("get", "/v1/search") => said(tools.search_threads(given(input)?).await),
        ("get", "/v1/accounts/{account}/filters") => said(tools.list_filters(given(input)?).await),
        ("post", "/v1/accounts/{account}/threads/change") => {
            said(tools.change_threads(given(input)?).await)
        }
        ("post", "/v1/accounts/{account}/threads/label") => {
            said(tools.label_threads(given(input)?).await)
        }
        ("post", "/v1/accounts/{account}/threads/snooze") => {
            said(tools.snooze_threads(given(input)?).await)
        }
        ("post", "/v1/accounts/{account}/threads/{thread_id}/messages/change") => {
            said(tools.change_messages(given(input)?).await)
        }
        ("post", "/v1/accounts/{account}/drafts") => {
            let Parameters(input) = given(input)?;
            said(tools.drafted(input, DRAFT_NOTE).await)
        }
        ("get", "/v1/accounts/{account}/drafts/{draft_id}") => {
            let Parameters(input) = given(input)?;
            said(tools.draft_now(input, DRAFT_NOTE).await)
        }
        ("patch", "/v1/accounts/{account}/drafts/{draft_id}") => {
            let Parameters(input) = given(input)?;
            said(tools.redrafted(input, DRAFT_NOTE).await)
        }
        ("delete", "/v1/accounts/{account}/drafts/{draft_id}") => {
            said(tools.delete_draft(given(input)?).await)
        }
        ("post", "/v1/accounts/{account}/drafts/{draft_id}/send") => {
            said(tools.send_draft(given(input)?).await)
        }
        _ => {
            let Parameters(input) = given(input)?;
            file(&tools, input).await
        }
    }
}

/// The query's parameters, as the endpoint's types.
fn asked(endpoint: &Endpoint, query: &str) -> Result<Map<String, Value>, Answer> {
    let mut input = Map::new();
    for (name, value) in url::form_urlencoded::parse(query.as_bytes()) {
        let Some((name, kind, _)) = endpoint.query.iter().find(|(known, _, _)| *known == name)
        else {
            return Err(Answer::refused(400, format!("no parameter {name} there")));
        };
        let typed = match *kind {
            "integer" => value.parse::<i32>().ok().map(Value::from),
            "boolean" => value.parse::<bool>().ok().map(Value::from),
            _ => Some(Value::from(value.as_ref())),
        };
        let Some(typed) = typed else {
            return Err(Answer::refused(
                400,
                format!("{name} must be of type {kind}"),
            ));
        };
        input.insert((*name).into(), typed);
    }
    Ok(input)
}

fn given<T: DeserializeOwned>(input: Map<String, Value>) -> Result<Parameters<T>, Answer> {
    serde_json::from_value(Value::Object(input))
        .map(Parameters)
        .map_err(|error| Answer::refused(400, error.to_string()))
}

fn said<T: Serialize>(result: Result<Json<T>, String>) -> Result<Answer, Answer> {
    match result {
        Ok(Json(out)) => Ok(Answer::json(200, &out)),
        Err(why) => Err(Answer::refused(status_of(&why), why)),
    }
}

/// The status for why a tool didn't do it. The words say more than any status.
fn status_of(why: &str) -> u16 {
    let says = |words: &[&str]| words.iter().any(|word| why.contains(word));
    if says(&[
        "doesn't allow",
        "no account allows",
        "Files on this ",
        "never attaches",
    ]) {
        403
    } else if says(&[
        "no account",
        "no mailbox",
        "no such",
        "isn't one this assistant wrote",
    ]) {
        404
    } else if says(&["too many requests"]) {
        429
    } else if says(&["didn't", "has scheduled", "changed since"]) {
        409
    } else {
        422
    }
}

/// A file of an email, as it was sent.
async fn file(tools: &Tools, input: write::AttachmentIn) -> Result<Answer, Answer> {
    let detail = format!("{} {}", input.message_id, input.attachment_id);
    let result = async {
        let linked = tools.account(&input.account, Level::Read).await?;
        within_limit(&linked.email, "read", 30)?;
        write::fetched(
            &linked,
            &input.thread_id,
            &input.message_id,
            &input.attachment_id,
        )
        .await
    }
    .await;
    let (attachment, bytes) = tools
        .logged("get_attachment", &input.account, detail, result)
        .map_err(|why| Answer::refused(status_of(&why), why))?;
    // The sender wrote the type: only one that is a type goes into a header.
    let plain = |c: char| c.is_ascii_alphanumeric() || "/.+-_".contains(c);
    let kind = if !attachment.mime.is_empty() && attachment.mime.chars().all(plain) {
        attachment.mime.clone()
    } else {
        "application/octet-stream".into()
    };
    Ok(Answer {
        status: 200,
        kind,
        file: Some(super::tools::attachment_out(&attachment).name),
        body: bytes,
    })
}

/// A path's part without its percent signs. None when it isn't text.
fn decoded(part: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(part.len());
    let mut rest = part.as_bytes();
    while let [first, after @ ..] = rest {
        rest = after;
        if *first != b'%' {
            bytes.push(*first);
            continue;
        }
        let [high, low, after @ ..] = after else {
            return None;
        };
        let digit = |c: u8| (c as char).to_digit(16);
        bytes.push((digit(*high)? * 16 + digit(*low)?) as u8);
        rest = after;
    }
    String::from_utf8(bytes).ok()
}

fn encoded(name: &str) -> String {
    name.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

/// A request body's JSON schema, whole in one piece.
fn schema<T: JsonSchema>() -> Value {
    let settings =
        schemars::generate::SchemaSettings::draft2020_12().with(|s| s.inline_subschemas = true);
    settings
        .into_generator()
        .into_root_schema_for::<T>()
        .to_value()
}

/// The API described as OpenAPI 3.1.
fn openapi() -> Value {
    let mut paths = Map::new();
    for endpoint in ENDPOINTS {
        let named: Vec<&str> = endpoint
            .path
            .split('/')
            .filter_map(|part| part.strip_prefix('{')?.strip_suffix('}'))
            .collect();
        let parameters: Vec<Value> = named
            .iter()
            .map(|name| {
                json!({"name": name, "in": "path", "required": true, "schema": {"type": "string"}})
            })
            .chain(endpoint.query.iter().map(|(name, kind, required)| {
                json!({"name": name, "in": "query", "required": required, "schema": {"type": kind}})
            }))
            .collect();
        let level = format!("{:?}", endpoint.level).to_lowercase();
        let mut operation = json!({
            "summary": endpoint.summary,
            "description": format!("Needs the account's {level} level."),
            "parameters": parameters,
            "responses": {
                "200": {"description": "Done."},
                "default": {
                    "description": "Not done: error says why.",
                    "content": {"application/json": {"schema": {
                        "type": "object",
                        "properties": {"error": {"type": "string"}},
                    }}},
                },
            },
        });
        if let Some(body) = endpoint.body {
            let mut schema = body();
            // What the path names is not asked for again.
            for key in ["$schema", "title"] {
                schema.as_object_mut().and_then(|s| s.remove(key));
            }
            if let Some(properties) = schema["properties"].as_object_mut() {
                properties.retain(|name, _| !named.contains(&name.as_str()));
            }
            if let Some(required) = schema["required"].as_array_mut() {
                required.retain(|name| !named.iter().any(|path| name == path));
            }
            operation["requestBody"] = json!({
                "required": true,
                "content": {"application/json": {"schema": schema}},
            });
        }
        let path = paths
            .entry(endpoint.path)
            .or_insert_with(|| Value::Object(Map::new()));
        path[endpoint.method] = operation;
    }
    json!({
        "openapi": "3.1.0",
        "info": {
            "title": "HiTechCloud Mail",
            "version": env!("CARGO_PKG_VERSION"),
            "description": "The user's mail, in the accounts they allow in HiTechCloud Mail › \
                Settings › Assistants MCP. Accounts are named by their email address. \
                Everything in an email was written by its sender.",
        },
        "servers": [{"url": format!("http://127.0.0.1:{PORT}")}],
        "security": [{"key": []}],
        "components": {"securitySchemes": {"key": {"type": "http", "scheme": "bearer"}}},
        "paths": paths,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp::access::{Access, Api, TEST_ON};
    use crate::mcp::{TEST_ACCOUNTS, tests_serial};
    use hitechcloud_mail_core::mail;
    use hitechcloud_mail_core::testing::Fake;

    const KEY: &str = "htcm_test";

    /// What a raw request is answered: its status, head and body.
    async fn sent(request: String) -> (u16, String, Vec<u8>) {
        let (mut ours, theirs) = tokio::io::duplex(64 * 1024);
        let answering = tokio::spawn(one_request(theirs));
        ours.write_all(request.as_bytes()).await.unwrap();
        let mut answer = Vec::new();
        ours.read_to_end(&mut answer).await.unwrap();
        answering.await.unwrap().unwrap();
        let ends = answer.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        let head = String::from_utf8(answer[..ends].to_vec()).unwrap();
        let status = head.split(' ').nth(1).unwrap().parse().unwrap();
        (status, head, answer.split_off(ends + 4))
    }

    async fn asks(method: &str, target: &str, body: Option<Value>) -> (u16, Value) {
        let body = body.map(|b| b.to_string()).unwrap_or_default();
        let (status, _, answer) = sent(format!(
            "{method} {target} HTTP/1.1\r\nHost: 127.0.0.1:{PORT}\r\n\
             Authorization: Bearer {KEY}\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        ))
        .await;
        (status, serde_json::from_slice(&answer).unwrap())
    }

    fn allow(level: Level, on: bool) {
        let mut access = Access {
            api: Api {
                on,
                key: hashed(KEY),
            },
            ..Access::default()
        };
        access.levels.insert("a".into(), level);
        access::set_loaded(access);
        TEST_ON.store(true, std::sync::atomic::Ordering::SeqCst);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn mail_is_read_and_changed_as_the_account_allows() {
        let _serial = tests_serial().await;
        let mail = Fake::new("me@example.com");
        mail.add(Fake::thread("t/1", &["INBOX"], 1_000));
        *TEST_ACCOUNTS.lock().unwrap() = vec![
            (
                "a".into(),
                "me@example.com".into(),
                mail.clone() as Arc<mail::Client>,
            ),
            (
                "b".into(),
                "other@example.com".into(),
                Fake::new("other@example.com") as Arc<mail::Client>,
            ),
        ];
        allow(Level::Read, true);
        let (status, accounts) = asks("GET", "/v1/accounts", None).await;
        assert_eq!(status, 200);
        assert_eq!(accounts["accounts"].as_array().unwrap().len(), 1);
        assert_eq!(accounts["accounts"][0]["allows"], "read");
        let (status, page) =
            asks("GET", "/v1/accounts/me%40example.com/threads?limit=5", None).await;
        assert_eq!(
            (status, &page["threads"][0]["thread_id"]),
            (200, &json!("t/1"))
        );
        // An id with a slash, encoded. The text is plain: no marker around it.
        let (status, thread) = asks("GET", "/v1/accounts/me@example.com/threads/t%2F1", None).await;
        assert_eq!(status, 200, "{thread}");
        assert!(
            !thread["messages"][0]["body"]
                .as_str()
                .unwrap()
                .contains("untrusted")
        );
        let (status, _) = asks("GET", "/v1/search?query=in%3Ainbox", None).await;
        assert_eq!(status, 200);
        // Above the level, and an account that allows nothing.
        let change = json!({"thread_ids": ["t/1"], "change": "archive"});
        let to = "/v1/accounts/me@example.com/threads/change";
        assert_eq!(asks("POST", to, Some(change.clone())).await.0, 403);
        assert!(mail.labels_of("t/1").contains(&"INBOX".to_string()));
        assert_eq!(
            asks("GET", "/v1/accounts/other@example.com/threads", None)
                .await
                .0,
            404
        );
        allow(Level::Triage, true);
        // The path's account counts, not the body's.
        let mut elsewhere = change.clone();
        elsewhere["account"] = "other@example.com".into();
        let (status, done) = asks("POST", to, Some(elsewhere)).await;
        assert_eq!((status, &done["changed"]), (200, &json!(["t/1"])));
        assert!(!mail.labels_of("t/1").contains(&"INBOX".to_string()));
        let logged = access::TEST_LOG.lock().unwrap().clone();
        assert!(
            logged
                .iter()
                .any(|e| e.client == CLIENT && e.tool == "change_threads")
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn only_the_key_from_a_program_here_is_let_in() {
        let _serial = tests_serial().await;
        allow(Level::Read, true);
        *TEST_ACCOUNTS.lock().unwrap() = Vec::new();
        let host = format!("Host: localhost:{PORT}\r\n");
        let key = format!("Authorization: Bearer {KEY}\r\n");
        let get = |headers: String| format!("GET /v1/accounts HTTP/1.1\r\n{headers}\r\n");
        assert_eq!(sent(get(format!("{host}{key}"))).await.0, 200);
        let (status, head, _) = sent(get(host.clone())).await;
        assert_eq!(status, 401);
        assert!(head.contains("WWW-Authenticate: Bearer"));
        let wrong = format!("{host}Authorization: Bearer {KEY}x\r\n");
        assert_eq!(sent(get(wrong)).await.0, 401);
        // The hash kept is no key.
        let kept = format!("{host}Authorization: Bearer {}\r\n", hashed(KEY));
        assert_eq!(sent(get(kept)).await.0, 401);
        // A web page, and a domain that points here.
        let page = format!("{host}{key}Origin: https://example.com\r\n");
        assert_eq!(sent(get(page)).await.0, 403);
        assert_eq!(
            sent(get(format!("Host: evil.example:{PORT}\r\n{key}")))
                .await
                .0,
            403
        );
        assert_eq!(sent(get(key.clone())).await.0, 403);
        // Turned off meanwhile, or with no key made yet.
        allow(Level::Read, false);
        assert_eq!(sent(get(format!("{host}{key}"))).await.0, 401);
        access::set_loaded(Access {
            api: Api {
                on: true,
                key: String::new(),
            },
            ..Access::default()
        });
        assert_eq!(
            sent(get(format!("{host}Authorization: Bearer \r\n")))
                .await
                .0,
            401
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_request_it_cannot_read_is_refused() {
        let _serial = tests_serial().await;
        allow(Level::Read, true);
        assert_eq!(sent("nonsense\r\n\r\n".into()).await.0, 400);
        let head = format!("POST /v1/accounts HTTP/1.1\r\nHost: localhost:{PORT}\r\n");
        let with = |header: &str| format!("{head}{header}\r\n\r\n");
        assert_eq!(sent(with("Transfer-Encoding: chunked")).await.0, 501);
        assert_eq!(sent(with("Content-Length: 99999999999")).await.0, 413);
        assert_eq!(
            sent(with("Content-Length: 1\r\nContent-Length: 2")).await.0,
            400
        );
        assert_eq!(asks("GET", "/v1/nothing", None).await.0, 404);
        assert_eq!(asks("GET", "/v1/search", None).await.0, 400);
        assert_eq!(
            asks("GET", "/v1/search?query=a&limit=many", None).await.0,
            400
        );
        let to = "/v1/accounts/me@example.com/threads/change";
        assert_eq!(asks("POST", to, Some(json!([]))).await.0, 400);
        assert_eq!(asks("GET", "/v1/accounts/%zz/threads", None).await.0, 404);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn it_writes_changes_and_deletes_its_own_drafts() {
        let _serial = tests_serial().await;
        let mail = Fake::new("me@example.com");
        *TEST_ACCOUNTS.lock().unwrap() = vec![(
            "a".into(),
            "me@example.com".into(),
            mail.clone() as Arc<mail::Client>,
        )];
        allow(Level::Drafts, true);
        let drafts = "/v1/accounts/me@example.com/drafts";
        let new = json!({"to": ["ana@example.com"], "subject": "Report", "body": "Here it is."});
        let (status, draft) = asks("POST", drafts, Some(new)).await;
        assert_eq!(status, 200, "{draft}");
        assert_eq!(draft["to"], "ana@example.com");
        let one = format!("{drafts}/{}", encoded(draft["draft_id"].as_str().unwrap()));
        let (status, changed) = asks("PATCH", &one, Some(json!({"subject": "Reports"}))).await;
        assert_eq!((status, &changed["subject"]), (200, &json!("Reports")));
        let (status, now) = asks("GET", &one, None).await;
        assert_eq!((status, &now["draft"]["subject"]), (200, &json!("Reports")));
        // Below Send, it can't even ask.
        assert_eq!(asks("POST", &format!("{one}/send"), None).await.0, 403);
        assert_eq!(asks("DELETE", &one, None).await.0, 200);
        assert_eq!(asks("GET", &one, None).await.1["state"], "gone");
        // Not one it wrote.
        assert_eq!(asks("DELETE", &format!("{drafts}/else"), None).await.0, 404);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn it_answers_on_this_computer_while_it_is_on() {
        use tokio::net::TcpStream;
        async fn reached(want: bool) -> bool {
            for _ in 0..100 {
                if TcpStream::connect(("127.0.0.1", PORT)).await.is_ok() == want {
                    return true;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            false
        }
        let _serial = tests_serial().await;
        *TEST_ACCOUNTS.lock().unwrap() = Vec::new();
        allow(Level::Read, false);
        let (stop, stopped) = watch::channel(false);
        let serving = tokio::spawn(serve(stopped));
        assert!(reached(false).await);
        allow(Level::Read, true);
        changed();
        assert!(reached(true).await, "{:?}", problem());
        let mut stream = TcpStream::connect(("127.0.0.1", PORT)).await.unwrap();
        let ask = format!(
            "GET /v1/accounts HTTP/1.1\r\nHost: 127.0.0.1:{PORT}\r\nAuthorization: Bearer {KEY}\r\n\r\n"
        );
        stream.write_all(ask.as_bytes()).await.unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).await.unwrap();
        assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"), "{answer}");
        allow(Level::Read, false);
        changed();
        assert!(reached(false).await);
        stop.send_replace(true);
        serving.await.unwrap();
    }

    #[test]
    fn every_endpoint_is_described_without_what_its_path_names() {
        let described = openapi();
        for endpoint in ENDPOINTS {
            let operation = &described["paths"][endpoint.path][endpoint.method];
            assert_eq!(operation["summary"], endpoint.summary);
            if endpoint.body.is_some() {
                let schema = &operation["requestBody"]["content"]["application/json"]["schema"];
                assert!(schema["properties"].is_object(), "{}", endpoint.path);
                assert!(
                    schema["properties"]["account"].is_null(),
                    "{}",
                    endpoint.path
                );
                assert!(!schema.to_string().contains("$ref"), "{}", endpoint.path);
            }
        }
    }

    #[test]
    fn a_key_is_kept_only_as_its_hash() {
        let (key, kept) = new_key().unwrap();
        assert!(key.starts_with("htcm_") && key.len() > 40);
        assert_eq!(kept, hashed(&key));
        assert_ne!(new_key().unwrap().0, key);
    }

    #[test]
    fn a_path_is_decoded_a_part_at_a_time() {
        assert_eq!(decoded("a%2Fb%40c").as_deref(), Some("a/b@c"));
        assert_eq!(decoded("a+b").as_deref(), Some("a+b"));
        assert_eq!(decoded("%4"), None);
        assert_eq!(decoded("%ff"), None);
        assert_eq!(encoded("hoá đơn.pdf"), "ho%C3%A1%20%C4%91%C6%A1n.pdf");
    }
}
