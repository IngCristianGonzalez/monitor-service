use axum::{
    extract::State,
    http::header,
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::{process::Command, sync::Arc};

mod platform;

const HTML: &str = include_str!("../static/index.html");
const CSS: &str = include_str!("../static/style.css");
const JS: &str = include_str!("../static/app.js");

#[derive(Clone)]
struct AppState {
    display: String,
}

#[derive(Serialize)]
struct Status {
    display: String,
    name: String,
    brightness: Option<u8>,
    brightness_max: Option<u8>,
    contrast: Option<u8>,
    contrast_max: Option<u8>,
    volume: Option<u8>,
    sharpness: Option<u8>,
    sharpness_max: Option<u8>,
    power_on: Option<bool>,
    power_raw: String,
    ok: bool,
    error: Option<String>,
}

#[derive(Deserialize)]
struct SetReq {
    code: String,
    value: u8,
}

#[derive(Deserialize)]
struct PowerReq {
    on: bool,
}

#[derive(Deserialize)]
struct OutputReq {
    enabled: bool,
}

#[derive(Deserialize)]
struct ModeReq {
    id: String,
}

#[derive(Deserialize)]
struct RotationReq {
    value: String,
}

#[derive(Deserialize)]
struct ScaleReq {
    value: String,
}

#[derive(Deserialize)]
struct LayoutReq {
    preset: String, // left | right | clone | noclone
}

fn run_cmd(prog: &str, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new(prog);
    cmd.args(args);
    let out = cmd
        .output()
        .map_err(|e| format!("no se pudo ejecutar {prog}: {e}"))?;
    let mut txt = String::from_utf8_lossy(&out.stdout).to_string();
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    if !err.trim().is_empty() {
        txt.push_str("\n");
        txt.push_str(&err);
    }
    if !out.status.success() && txt.trim().is_empty() {
        return Err(format!("{prog} falló: status {:?}", out.status.code()));
    }
    Ok(txt)
}

// sin timeout externo: ddcutil responde en <3s normalmente

fn parse_current_max(txt: &str) -> (Option<u8>, Option<u8>) {
    // busca "current value =   100, max value =   100"
    let mut cur = None;
    let mut max = None;
    if let Some(i) = txt.find("current value") {
        let sub = &txt[i..];
        let nums: Vec<u8> = sub
            .split(|c: char| !c.is_ascii_digit())
            .filter(|s| !s.is_empty())
            .filter_map(|s| s.parse().ok())
            .collect();
        if !nums.is_empty() {
            cur = Some(nums[0]);
        }
        if nums.len() >= 2 {
            max = Some(nums[1]);
        }
    } else if let Some(i) = txt.find("Volume level") {
        let sub = &txt[i..];
        let nums: Vec<u8> = sub
            .split(|c: char| !c.is_ascii_digit())
            .filter(|s| !s.is_empty())
            .filter_map(|s| s.parse().ok())
            .collect();
        if !nums.is_empty() {
            cur = Some(nums[0]);
        }
        max = Some(100);
    }
    (cur, max)
}

fn ddc_get(display: &str, code: &str) -> (Option<u8>, Option<u8>, String) {
    match run_cmd("ddcutil", &["--display", display, "getvcp", code]) {
        Ok(t) => {
            let (c, m) = parse_current_max(&t);
            (c, m, t.trim().to_string())
        }
        Err(e) => (None, None, e),
    }
}

fn get_status_blocking(display: &str) -> Status {
    let (b, bmax, _) = ddc_get(display, "10");
    let (c, cmax, _) = ddc_get(display, "12");
    let (v, _, _) = ddc_get(display, "62");
    let (s, smax, _) = ddc_get(display, "87");
    let (_, _, praw) = ddc_get(display, "D6");

    let power_on = if praw.contains("DPM: On") || praw.contains("sl=0x01") {
        Some(true)
    } else if praw.contains("DPM: Off") || praw.contains("sl=0x04") || praw.contains("0x05") {
        Some(false)
    } else {
        None
    };

    let ok = b.is_some() || c.is_some() || v.is_some();
    Status {
        display: display.to_string(),
        name: "HDMI-A-1 (secundaria KYY)".to_string(),
        brightness: b,
        brightness_max: bmax,
        contrast: c,
        contrast_max: cmax,
        volume: v,
        sharpness: s,
        sharpness_max: smax,
        power_on,
        power_raw: praw.chars().take(300).collect(),
        ok,
        error: if ok { None } else { Some("ddcutil no respondió".into()) },
    }
}

async fn api_status(State(st): State<Arc<AppState>>) -> impl IntoResponse {
    let disp = st.display.clone();
    let disp2 = disp.clone();
    let s = tokio::task::spawn_blocking(move || get_status_blocking(&disp2))
        .await
        .unwrap_or(Status {
            display: disp,
            name: "".into(),
            brightness: None,
            brightness_max: None,
            contrast: None,
            contrast_max: None,
            volume: None,
            sharpness: None,
            sharpness_max: None,
            power_on: None,
            power_raw: "".into(),
            ok: false,
            error: Some("task falló".into()),
        });
    Json(s)
}

async fn api_set(State(st): State<Arc<AppState>>, Json(req): Json<SetReq>) -> impl IntoResponse {
    // solo códigos permitidos para la secundaria
    let allowed = ["10", "12", "62", "87", "16", "18", "1A", "1a", "14", "6C", "6c", "6E", "6e", "70"];
    if !allowed.contains(&req.code.as_str()) {
        return Json(serde_json::json!({"ok":false,"error":"código no permitido"}));
    }
    let disp = st.display.clone();
    let code = req.code.clone();
    let val = req.value.to_string();
    let r = tokio::task::spawn_blocking(move || {
        run_cmd("ddcutil", &["--display", &disp, "setvcp", &code, &val])
    })
    .await;
    match r {
        Ok(Ok(out)) => Json(serde_json::json!({"ok":true,"out":out})),
        Ok(Err(e)) => Json(serde_json::json!({"ok":false,"error":e})),
        Err(e) => Json(serde_json::json!({"ok":false,"error":e.to_string()})),
    }
}

// Valores de fábrica medidos en la KYY (HDMI-A-1): brillo 100, contraste 50,
// volumen 100, nitidez 2/4, RGB 38/43/43, preset User1 (11), negros 80.
async fn api_reset(State(st): State<Arc<AppState>>) -> impl IntoResponse {
    let disp = st.display.clone();
    let r = tokio::task::spawn_blocking(move || {
        let pairs = [
            ("10", "100"),
            ("12", "50"),
            ("62", "100"),
            ("87", "2"),
            ("16", "38"),
            ("18", "43"),
            ("1A", "43"),
            ("14", "11"),
            ("6C", "80"),
            ("6E", "80"),
            ("70", "80"),
        ];
        let mut errors: Vec<String> = Vec::new();
        for (code, val) in pairs {
            if let Err(e) = run_cmd("ddcutil", &["--display", &disp, "setvcp", code, val]) {
                errors.push(format!("{code}: {e}"));
            }
        }
        errors
    })
    .await;
    match r {
        Ok(errs) if errs.is_empty() => Json(serde_json::json!({"ok":true})),
        Ok(errs) => Json(serde_json::json!({"ok":false,"error":errs.join("; ")})),
        Err(e) => Json(serde_json::json!({"ok":false,"error":e.to_string()})),
    }
}

async fn api_power(State(st): State<Arc<AppState>>, Json(req): Json<PowerReq>) -> impl IntoResponse {
    let disp = st.display.clone();
    let val = if req.on { "01" } else { "04" };
    let r = tokio::task::spawn_blocking(move || {
        run_cmd("ddcutil", &["--display", &disp, "setvcp", "D6", val])
    })
    .await;
    match r {
        Ok(Ok(out)) => Json(serde_json::json!({"ok":true,"out":out})),
        Ok(Err(e)) => Json(serde_json::json!({"ok":false,"error":e})),
        Err(e) => Json(serde_json::json!({"ok":false,"error":e.to_string()})),
    }
}

async fn api_output(Json(req): Json<OutputReq>) -> impl IntoResponse {
    let arg = if req.enabled {
        "output.HDMI-A-1.enable"
    } else {
        "output.HDMI-A-1.disable"
    };
    let r = tokio::task::spawn_blocking(move || run_cmd("kscreen-doctor", &[arg])).await;
    match r {
        Ok(Ok(out)) => Json(serde_json::json!({"ok":true,"out":out})),
        Ok(Err(e)) => Json(serde_json::json!({"ok":false,"error":e})),
        Err(e) => Json(serde_json::json!({"ok":false,"error":e.to_string()})),
    }
}

async fn api_modes() -> impl IntoResponse {
    let r = tokio::task::spawn_blocking(|| run_cmd("kscreen-doctor", &["-j"])).await;
    let txt = match r {
        Ok(Ok(t)) => t,
        Ok(Err(e)) => return Json(serde_json::json!({"ok":false,"error":e})),
        Err(e) => return Json(serde_json::json!({"ok":false,"error":e.to_string()})),
    };
    let v: serde_json::Value = match serde_json::from_str(&txt) {
        Ok(v) => v,
        Err(e) => return Json(serde_json::json!({"ok":false,"error":format!("json: {e}")})),
    };
    let outs = if v.is_array() { v.clone() } else { v.get("outputs").cloned().unwrap_or(serde_json::Value::Null) };
    let mut hdmi = serde_json::Value::Null;
    if let Some(arr) = outs.as_array() {
        for o in arr {
            if o.get("name").and_then(|n| n.as_str()) == Some("HDMI-A-1") {
                hdmi = o.clone();
                break;
            }
        }
    }
    Json(serde_json::json!({"ok":true,"hdmi":hdmi}))
}

async fn api_mode(Json(req): Json<ModeReq>) -> impl IntoResponse {
    let id = req.id.trim().to_string();
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
        return Json(serde_json::json!({"ok":false,"error":"id inválido"}));
    }
    let arg = format!("output.HDMI-A-1.mode.{id}");
    let r = tokio::task::spawn_blocking(move || run_cmd("kscreen-doctor", &[arg.as_str()])).await;
    match r {
        Ok(Ok(out)) => Json(serde_json::json!({"ok":true,"out":out})),
        Ok(Err(e)) => Json(serde_json::json!({"ok":false,"error":e})),
        Err(e) => Json(serde_json::json!({"ok":false,"error":e.to_string()})),
    }
}

async fn api_rotation(Json(req): Json<RotationReq>) -> impl IntoResponse {
    let v = req.value.to_lowercase();
    let allowed = ["none", "left", "right", "inverted", "normal"];
    // kscreen usa none/left/right/inverted ; mapeamos normal->none
    let kv = if v == "normal" { "none".to_string() } else { v.clone() };
    if !allowed.contains(&v.as_str()) {
        return Json(serde_json::json!({"ok":false,"error":"rotación inválida: none/left/right/inverted"}));
    }
    let arg = format!("output.HDMI-A-1.rotation.{kv}");
    let r = tokio::task::spawn_blocking(move || run_cmd("kscreen-doctor", &[arg.as_str()])).await;
    match r {
        Ok(Ok(out)) => Json(serde_json::json!({"ok":true,"out":out})),
        Ok(Err(e)) => Json(serde_json::json!({"ok":false,"error":e})),
        Err(e) => Json(serde_json::json!({"ok":false,"error":e.to_string()})),
    }
}

async fn api_scale(Json(req): Json<ScaleReq>) -> impl IntoResponse {
    let v = req.value.trim().to_string();
    // permitimos 1, 1.25, 1.5, 1.75, 2
    let arg = format!("output.HDMI-A-1.scale.{v}");
    let r = tokio::task::spawn_blocking(move || run_cmd("kscreen-doctor", &[arg.as_str()])).await;
    match r {
        Ok(Ok(out)) => Json(serde_json::json!({"ok":true,"out":out})),
        Ok(Err(e)) => Json(serde_json::json!({"ok":false,"error":e})),
        Err(e) => Json(serde_json::json!({"ok":false,"error":e.to_string()})),
    }
}

async fn api_layout(Json(req): Json<LayoutReq>) -> impl IntoResponse {
    let args: Vec<String> = match req.preset.as_str() {
        "left" => vec![
            "output.HDMI-A-1.mirror.none".into(),
            "output.HDMI-A-1.position.0,0".into(),
            "output.eDP-1.position.1920,0".into(),
        ],
        "right" => vec![
            "output.HDMI-A-1.mirror.none".into(),
            "output.eDP-1.position.0,0".into(),
            "output.HDMI-A-1.position.1920,0".into(),
        ],
        "clone" => vec!["output.HDMI-A-1.mirror.eDP-1".into()],
        "noclone" => vec![
            "output.HDMI-A-1.mirror.none".into(),
            "output.HDMI-A-1.position.0,0".into(),
            "output.eDP-1.position.1920,0".into(),
        ],
        _ => return Json(serde_json::json!({"ok":false,"error":"preset: left/right/clone/noclone"})),
    };
    let r = tokio::task::spawn_blocking(move || {
        let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        run_cmd("kscreen-doctor", &refs)
    })
    .await;
    match r {
        Ok(Ok(out)) => Json(serde_json::json!({"ok":true,"out":out})),
        Ok(Err(e)) => Json(serde_json::json!({"ok":false,"error":e})),
        Err(e) => Json(serde_json::json!({"ok":false,"error":e.to_string()})),
    }
}

async fn index() -> Html<&'static str> {
    Html(HTML)
}
async fn css() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "text/css")], CSS)
}
async fn js() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "text/javascript")], JS)
}

async fn api_info() -> impl IntoResponse {
    Json(serde_json::json!({
        "ok": true,
        "os": platform::os(),
        "arch": std::env::consts::ARCH,
        "ddc_backend": platform::backend_ddc(),
        "ddc_available": platform::ddc_available(),
        "kscreen_available": platform::kscreen_available(),
        "linux_kde": platform::kscreen_available(),
        "notes": if platform::kscreen_available() {
            "Soporte completo: DDC + resolución KDE"
        } else if cfg!(target_os = "linux") {
            "Instala ddcutil y kscreen-doctor para soporte completo"
        } else if cfg!(target_os = "windows") {
            "En Windows instala ControlMyMonitor (NirSoft) o ddcutil-win. La resolución KDE no aplica; el brillo DDC sigue disponible si hay backend."
        } else if cfg!(target_os = "macos") {
            "En macOS instala m1ddc (Apple Silicon) o ddcctl (Intel) o ddcutil vía brew. La resolución KDE no aplica."
        } else {
            "OS no reconocido"
        }
    }))
}

#[tokio::main]
async fn main() {
    let display = std::env::var("DISPLAY_ID").unwrap_or_else(|_| "1".into());
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8787);
    let state = Arc::new(AppState { display });

    let app = Router::new()
        .route("/", get(index))
        .route("/style.css", get(css))
        .route("/app.js", get(js))
        .route("/api/info", get(api_info))
        .route("/api/status", get(api_status))
        .route("/api/set", post(api_set))
        .route("/api/reset", post(api_reset))
        .route("/api/power", post(api_power))
        .route("/api/output", post(api_output))
        .route("/api/modes", get(api_modes))
        .route("/api/mode", post(api_mode))
        .route("/api/rotation", post(api_rotation))
        .route("/api/scale", post(api_scale))
        .route("/api/layout", post(api_layout))
        .with_state(state);

    let addr = format!("127.0.0.1:{port}");
    println!("monitor-service en http://{addr}  (DISPLAY_ID=1 = HDMI-A-1 secundaria)");
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
