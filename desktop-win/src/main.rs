use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, ACCEPT_RANGES, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, LOCATION, RANGE, USER_AGENT};
use reqwest::redirect::Policy;
use reqwest::Method;
use std::io::Read;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, ToSocketAddrs};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tiny_http::{Header, Method as HttpMethod, Request, Response, Server, StatusCode};
use url::Url;

const DEFAULT_PORT: u16 = 8080;
const MAX_REDIRECTS: usize = 5;
const MAX_MANIFEST_BYTES: usize = 5 * 1024 * 1024;
const DEFAULT_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";

const ASSET_INDEX: &[u8] = include_bytes!("../../index.html");
const ASSET_HLS: &[u8] = include_bytes!("../../vendor/hls.js");
const ASSET_MPEGTS: &[u8] = include_bytes!("../../vendor/mpegts.js");
const ASSET_FAVICON: &[u8] = include_bytes!("../../favicon.svg");
const ASSET_ICON: &[u8] = include_bytes!("../../icon-192.png");
const ASSET_MANIFEST: &[u8] = include_bytes!("../../manifest.webmanifest");
const ASSET_SAMPLE: &[u8] = include_bytes!("../../sample.m3u");

fn hdr(name: &str, value: &str) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes()).expect("valid static header")
}

fn cors_headers() -> Vec<Header> {
    vec![
        hdr("Access-Control-Allow-Origin", "*"),
        hdr("Access-Control-Allow-Methods", "GET, HEAD, OPTIONS"),
        hdr("Access-Control-Allow-Headers", "Range, Content-Type"),
        hdr("Cache-Control", "no-store"),
    ]
}

fn respond_text(req: Request, status: u16, body: &str, with_cors: bool) {
    let mut headers = vec![hdr("Content-Type", "text/plain; charset=utf-8")];
    if with_cors {
        headers.extend(cors_headers());
    }
    let resp = Response::from_string(body.to_string())
        .with_status_code(StatusCode(status))
        .with_header(headers.remove(0));
    let mut resp = resp;
    for h in headers {
        resp.add_header(h);
    }
    let _ = req.respond(resp);
}

fn respond_asset(req: Request, is_head: bool, bytes: &'static [u8], content_type: &str, cache_control: &str) {
    let headers = vec![
        hdr("Content-Type", content_type),
        hdr("Cache-Control", cache_control),
        hdr("X-Content-Type-Options", "nosniff"),
        hdr("Referrer-Policy", "no-referrer"),
    ];
    if is_head {
        let mut resp = Response::empty(StatusCode(200));
        resp.add_header(hdr("Content-Length", &bytes.len().to_string()));
        for h in headers {
            resp.add_header(h);
        }
        let _ = req.respond(resp);
        return;
    }
    let resp = Response::new(
        StatusCode(200),
        headers,
        std::io::Cursor::new(bytes),
        Some(bytes.len()),
        None,
    );
    let _ = req.respond(resp);
}

fn is_private_v4(ip: Ipv4Addr) -> bool {
    let [a, b, _, _] = ip.octets();
    a == 0
        || a == 10
        || a == 127
        || (a == 169 && b == 254)
        || (a == 172 && (16..=31).contains(&b))
        || (a == 192 && b == 168)
        || (a == 100 && (64..=127).contains(&b))
}

fn is_private_v6(ip: Ipv6Addr) -> bool {
    if ip.is_unspecified() || ip.is_loopback() {
        return true;
    }
    let seg0 = ip.segments()[0];
    if (seg0 & 0xfe00) == 0xfc00 || (seg0 & 0xffc0) == 0xfe80 {
        return true;
    }
    if let Some(v4) = ip.to_ipv4_mapped() {
        return is_private_v4(v4);
    }
    false
}

fn is_private_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_private_v4(v4),
        IpAddr::V6(v6) => is_private_v6(v6),
    }
}

fn validate_target(raw: &str) -> Result<Url, (u16, &'static str)> {
    let parsed = Url::parse(raw).map_err(|_| (400, "Invalid url"))?;
    match parsed.scheme() {
        "http" | "https" => {}
        _ => return Err((400, "Only http/https allowed")),
    }
    let host_raw = parsed.host_str().ok_or((400, "Invalid url"))?;
    let host = host_raw.trim_matches(|c| c == '[' || c == ']').to_ascii_lowercase();
    if host.is_empty() || host == "localhost" || host.ends_with(".localhost") || host.ends_with(".local") {
        return Err((403, "Blocked host"));
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        if is_private_ip(ip) {
            return Err((403, "Blocked host"));
        }
        return Ok(parsed);
    }
    let port = parsed.port_or_known_default().unwrap_or(80);
    let addrs = (host.as_str(), port)
        .to_socket_addrs()
        .map_err(|_| (502, "Host resolution failed"))?;
    let mut found = false;
    for addr in addrs {
        found = true;
        if is_private_ip(addr.ip()) {
            return Err((403, "Blocked host"));
        }
    }
    if !found {
        return Err((502, "Host resolution failed"));
    }
    Ok(parsed)
}

fn encode_proxy_url(abs_url: &str, ua_suffix: &str) -> String {
    format!(
        "/proxy?url={}{}",
        utf8_percent_encode(abs_url, NON_ALPHANUMERIC),
        ua_suffix
    )
}

fn rewrite_uri_attrs(line: &str, base: &Url, ua_suffix: &str) -> String {
    let mut out = String::with_capacity(line.len() + 64);
    let mut rest = line;
    while let Some(pos) = rest.find("URI=\"") {
        out.push_str(&rest[..pos + 5]);
        let after = &rest[pos + 5..];
        if let Some(end) = after.find('"') {
            let uri = &after[..end];
            if let Ok(abs) = base.join(uri) {
                out.push_str(&encode_proxy_url(abs.as_str(), ua_suffix));
            } else {
                out.push_str(uri);
            }
            out.push('"');
            rest = &after[end + 1..];
        } else {
            out.push_str(after);
            return out;
        }
    }
    out.push_str(rest);
    out
}

fn rewrite_m3u8(body: &str, base: &Url, ua_param: &str) -> String {
    let ua_suffix = if ua_param.is_empty() {
        String::new()
    } else {
        format!("&ua={}", utf8_percent_encode(ua_param, NON_ALPHANUMERIC))
    };
    body.lines()
        .map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                return String::new();
            }
            if trimmed.starts_with('#') {
                return rewrite_uri_attrs(line, base, &ua_suffix);
            }
            match base.join(trimmed) {
                Ok(abs) => encode_proxy_url(abs.as_str(), &ua_suffix),
                Err(_) => line.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn handle_proxy(req: Request, parsed_req: &Url, client: &Client) {
    let is_head = *req.method() == HttpMethod::Head;
    let mut target = String::new();
    let mut ua = String::new();
    for (k, v) in parsed_req.query_pairs() {
        if k == "url" {
            target = v.into_owned();
        } else if k == "ua" {
            ua = v.into_owned();
        }
    }
    if target.is_empty() {
        respond_text(req, 400, "Missing ?url=", true);
        return;
    }

    let mut current = match validate_target(&target) {
        Ok(u) => u,
        Err((code, msg)) => {
            respond_text(req, code, msg, true);
            return;
        }
    };

    let range_hdr = req
        .headers()
        .iter()
        .find(|h| h.field.equiv("Range"))
        .map(|h| h.value.as_str().to_string());

    let mut req_headers = HeaderMap::new();
    let ua_val = if ua.is_empty() { DEFAULT_UA } else { ua.as_str() };
    if let Ok(v) = HeaderValue::from_str(ua_val) {
        req_headers.insert(USER_AGENT, v);
    }
    req_headers.insert(ACCEPT, HeaderValue::from_static("*/*"));
    if let Some(r) = range_hdr.as_deref() {
        if let Ok(v) = HeaderValue::from_str(r) {
            req_headers.insert(RANGE, v);
        }
    }

    let method = if is_head { Method::HEAD } else { Method::GET };
    let mut redirects = 0;
    let upstream = loop {
        let resp = match client
            .request(method.clone(), current.clone())
            .headers(req_headers.clone())
            .send()
        {
            Ok(r) => r,
            Err(e) => {
                respond_text(req, 502, &format!("Proxy error: {}", e), true);
                return;
            }
        };
        let code = resp.status().as_u16();
        if matches!(code, 301 | 302 | 303 | 307 | 308) {
            if let Some(loc) = resp.headers().get(LOCATION).and_then(|v| v.to_str().ok()) {
                if redirects >= MAX_REDIRECTS {
                    respond_text(req, 502, "Too many redirects", true);
                    return;
                }
                let next = match current.join(loc) {
                    Ok(u) => u,
                    Err(_) => {
                        respond_text(req, 502, "Invalid redirect URL", true);
                        return;
                    }
                };
                match validate_target(next.as_str()) {
                    Ok(valid) => {
                        current = valid;
                        redirects += 1;
                        continue;
                    }
                    Err((err_code, msg)) => {
                        respond_text(req, err_code, msg, true);
                        return;
                    }
                }
            }
        }
        break resp;
    };

    let status = upstream.status().as_u16();
    let ct = upstream
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let path_low = current.path().to_ascii_lowercase();
    let is_manifest = ct.to_ascii_lowercase().contains("mpegurl")
        || path_low.ends_with(".m3u8")
        || path_low.ends_with(".m3u");

    if is_manifest && !is_head {
        let mut buf = Vec::new();
        let mut limited = upstream.take((MAX_MANIFEST_BYTES + 1) as u64);
        if let Err(e) = limited.read_to_end(&mut buf) {
            respond_text(req, 502, &format!("Proxy read error: {}", e), true);
            return;
        }
        if buf.len() > MAX_MANIFEST_BYTES {
            respond_text(req, 502, "Manifest too large", true);
            return;
        }
        let raw = String::from_utf8_lossy(&buf);
        let rewritten = rewrite_m3u8(&raw, &current, &ua);
        let mut resp = Response::from_string(rewritten).with_status_code(StatusCode(status));
        resp.add_header(hdr("Content-Type", "application/vnd.apple.mpegurl; charset=utf-8"));
        for h in cors_headers() {
            resp.add_header(h);
        }
        let _ = req.respond(resp);
        return;
    }

    let mut out_headers = cors_headers();
    let copy_keys = [
        (CONTENT_TYPE, "Content-Type"),
        (CONTENT_LENGTH, "Content-Length"),
        (CONTENT_RANGE, "Content-Range"),
        (ACCEPT_RANGES, "Accept-Ranges"),
    ];
    let mut content_len: Option<usize> = None;
    for (src_key, out_name) in copy_keys {
        if let Some(val) = upstream.headers().get(&src_key).and_then(|v| v.to_str().ok()) {
            if src_key == CONTENT_LENGTH {
                if let Ok(n) = val.parse::<usize>() {
                    content_len = Some(n);
                }
            }
            if let Ok(h) = Header::from_bytes(out_name.as_bytes(), val.as_bytes()) {
                out_headers.push(h);
            }
        }
    }

    if is_head {
        let mut resp = Response::empty(StatusCode(status));
        for h in out_headers {
            resp.add_header(h);
        }
        let _ = req.respond(resp);
        return;
    }

    let mut resp = Response::new(StatusCode(status), vec![], upstream, content_len, None);
    for h in out_headers {
        resp.add_header(h);
    }
    let _ = req.respond(resp);
}

#[derive(Default)]
struct LifecycleState {
    auto_exit: bool,
    last_heartbeat: Option<Instant>,
    bye_at: Option<Instant>,
}

fn handle_request(req: Request, client: &Client, lifecycle: &Arc<Mutex<LifecycleState>>) {
    let url_str = format!("http://127.0.0.1{}", req.url());
    let parsed = match Url::parse(&url_str) {
        Ok(u) => u,
        Err(_) => {
            respond_text(req, 400, "Bad request", false);
            return;
        }
    };

    if *req.method() == HttpMethod::Options {
        let mut resp = Response::empty(StatusCode(204));
        for h in cors_headers() {
            resp.add_header(h);
        }
        let _ = req.respond(resp);
        return;
    }

    let path = parsed.path();
    if path == "/__heartbeat" {
        if let Ok(mut st) = lifecycle.lock() {
            st.last_heartbeat = Some(Instant::now());
            st.bye_at = None;
        }
        let _ = req.respond(Response::empty(StatusCode(204)).with_header(hdr("Cache-Control", "no-store")));
        return;
    }
    if path == "/__bye" {
        if let Ok(mut st) = lifecycle.lock() {
            if st.auto_exit {
                st.bye_at = Some(Instant::now());
            }
        }
        let _ = req.respond(Response::empty(StatusCode(204)).with_header(hdr("Cache-Control", "no-store")));
        return;
    }
    if path == "/proxy" {
        handle_proxy(req, &parsed, client);
        return;
    }

    let is_head = *req.method() == HttpMethod::Head;
    if !matches!(*req.method(), HttpMethod::Get | HttpMethod::Head) {
        respond_text(req, 405, "Method not allowed", false);
        return;
    }

    match path {
        "/" | "/index.html" => respond_asset(req, is_head, ASSET_INDEX, "text/html; charset=utf-8", "no-cache, must-revalidate"),
        "/vendor/hls.js" | "/hls.js" => respond_asset(req, is_head, ASSET_HLS, "application/javascript; charset=utf-8", "public, max-age=604800, immutable"),
        "/vendor/mpegts.js" | "/mpegts.js" => respond_asset(req, is_head, ASSET_MPEGTS, "application/javascript; charset=utf-8", "public, max-age=604800, immutable"),
        "/favicon.svg" => respond_asset(req, is_head, ASSET_FAVICON, "image/svg+xml", "public, max-age=86400"),
        "/icon-192.png" => respond_asset(req, is_head, ASSET_ICON, "image/png", "public, max-age=86400"),
        "/manifest.webmanifest" => respond_asset(req, is_head, ASSET_MANIFEST, "application/manifest+json; charset=utf-8", "public, max-age=3600"),
        "/sample.m3u" => respond_asset(req, is_head, ASSET_SAMPLE, "audio/x-mpegurl; charset=utf-8", "no-cache, must-revalidate"),
        _ => respond_text(req, 404, "Not found", false),
    }
}

#[cfg(target_os = "windows")]
fn open_app_window(url: &str) {
    let mut candidates: Vec<String> = Vec::new();
    for env_key in ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"] {
        if let Ok(base) = std::env::var(env_key) {
            candidates.push(format!(r"{}\Microsoft\Edge\Application\msedge.exe", base));
            candidates.push(format!(r"{}\Google\Chrome\Application\chrome.exe", base));
        }
    }
    for exe in candidates {
        if std::path::Path::new(&exe).exists() {
            let arg = format!("--app={}", url);
            if Command::new(&exe)
                .arg(arg)
                .arg("--window-size=1280,760")
                .spawn()
                .is_ok()
            {
                return;
            }
        }
    }
    let _ = Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
}

#[cfg(target_os = "macos")]
fn open_app_window(url: &str) {
    let candidates = [
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
        "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser",
    ];
    for exe in candidates {
        if std::path::Path::new(exe).exists() {
            if Command::new(exe)
                .arg(format!("--app={}", url))
                .arg("--window-size=1280,760")
                .spawn()
                .is_ok()
            {
                return;
            }
        }
    }
    let _ = Command::new("open").arg(url).spawn();
}

#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
fn open_app_window(url: &str) {
    let _ = Command::new("xdg-open").arg(url).spawn();
}

fn server_already_running(client: &Client, url: &str) -> bool {
    match client.get(url).timeout(Duration::from_secs(2)).send() {
        Ok(r) if r.status().is_success() => r
            .text()
            .map(|t| t.contains("SNTV"))
            .unwrap_or(false),
        _ => false,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut no_browser = false;
    let mut auto_exit = false;
    let mut port: u16 = DEFAULT_PORT;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--no-browser" => no_browser = true,
            "--auto-exit" => auto_exit = true,
            "--port" => {
                if let Some(val) = args.get(i + 1) {
                    if let Ok(p) = val.parse::<u16>() {
                        port = p;
                    }
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    let client = Arc::new(
        Client::builder()
            .redirect(Policy::none())
            .connect_timeout(Duration::from_secs(10))
            .build()
            .expect("HTTP client init failed"),
    );

    let bind_addr = format!("127.0.0.1:{}", port);
    let app_url = format!("http://{}/", bind_addr);

    let server = match Server::http(&bind_addr) {
        Ok(s) => s,
        Err(e) => {
            if port == DEFAULT_PORT && server_already_running(&client, &app_url) {
                println!("SNTV Player is already running at {}", app_url);
                if !no_browser {
                    open_app_window(&app_url);
                }
                return;
            }
            eprintln!("Failed to bind {}: {}", bind_addr, e);
            std::process::exit(1);
        }
    };

    println!("====================================================");
    println!("  SNTV Player v3.4.11 (Desktop Launcher)");
    println!("  Running at: {}", app_url);
    println!("  Local /proxy enabled (supports http://, raw IP, jmp2.uk)");
    println!("  Close this window or press Ctrl+C to stop SNTV.");
    println!("====================================================");

    if !no_browser {
        open_app_window(&app_url);
    }

    let effective_auto_exit = auto_exit || !no_browser;
    let lifecycle = Arc::new(Mutex::new(LifecycleState {
        auto_exit: effective_auto_exit,
        last_heartbeat: None,
        bye_at: None,
    }));
    if effective_auto_exit {
        let lc = Arc::clone(&lifecycle);
        thread::spawn(move || loop {
            thread::sleep(Duration::from_millis(500));
            let should_exit = match lc.lock() {
                Ok(st) => {
                    let bye_expired = st
                        .bye_at
                        .map(|t| t.elapsed() >= Duration::from_secs(4))
                        .unwrap_or(false);
                    let hb_expired = st
                        .last_heartbeat
                        .map(|t| t.elapsed() >= Duration::from_secs(180))
                        .unwrap_or(false);
                    bye_expired || hb_expired
                }
                Err(_) => false,
            };
            if should_exit {
                println!("Player window closed — stopping SNTV Player.");
                std::process::exit(0);
            }
        });
    }

    for request in server.incoming_requests() {
        let client_ref = Arc::clone(&client);
        let lc_ref = Arc::clone(&lifecycle);
        thread::spawn(move || {
            handle_request(request, &client_ref, &lc_ref);
        });
    }
}
