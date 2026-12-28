//! JSON 预览器：双击 .json 文件，用 Chrome/Edge 应用窗口以树形结构显示（只读）。
//!
//! 直接双击 exe（不带参数）：询问后安装，已安装时询问是否卸载。
//! 用法：jsonview.exe <文件.json> | --install [--quiet] | --uninstall
//! 本地 127.0.0.1 随机端口，带随机令牌，窗口关闭后自动退出。
#![windows_subsystem = "windows"]

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

use serde_json::{json, Value};
use tiny_http::{Header, Method, Request, Response, Server};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, IDYES, MB_DEFBUTTON2, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK, MB_YESNO,
};
use winreg::enums::{RegType, HKEY_CURRENT_USER, KEY_SET_VALUE};
use winreg::{RegKey, RegValue};

/// Chrome 后台页面的定时器最慢 1 分钟一次
const IDLE_TIMEOUT: Duration = Duration::from_secs(150);
/// 关闭页面后等待（刷新页面时会马上再 ping）
const BYE_GRACE: Duration = Duration::from_secs(4);

const PROGID: &str = "JsonViewer.json";
const EXTS: [&str; 3] = [".json", ".jsonl", ".ndjson"];
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
// 界面文件直接编进 exe
const VIEWER_HTML: &str = include_str!("../app/viewer.html");
const ICON: &[u8] = include_bytes!("../app/jsonview.ico");

struct App {
    path: PathBuf,
    token: String,
    state: Mutex<Alive>,
}

struct Alive {
    last_ping: Instant,
    bye_at: Option<Instant>,
}

// ---------- 文件读写 ----------

fn mtime(path: &Path) -> f64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// 返回（文本，是否有无法识别的字节，修改时间）。支持 UTF-8 和带 BOM 的 UTF-16（PowerShell 常见输出）
fn read_file(path: &Path) -> std::io::Result<(String, bool, f64)> {
    let m = mtime(path); // 先取时间：读取途中文件被改时，下次心跳会再刷新
    let raw = std::fs::read(path)?;
    let (text, lossy) = decode(&raw);
    Ok((text, lossy, m))
}

fn decode(raw: &[u8]) -> (String, bool) {
    let utf16 = |b: &[u8], f: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = b.chunks_exact(2).map(|c| f([c[0], c[1]])).collect();
        match String::from_utf16(&units) {
            Ok(s) => (s, false),
            Err(_) => (String::from_utf16_lossy(&units), true),
        }
    };
    if let Some(b) = raw.strip_prefix(b"\xFF\xFE") {
        return utf16(b, u16::from_le_bytes);
    }
    if let Some(b) = raw.strip_prefix(b"\xFE\xFF") {
        return utf16(b, u16::from_be_bytes);
    }
    let raw = raw.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(raw);
    match std::str::from_utf8(raw) {
        Ok(s) => (s.to_owned(), false),
        Err(_) => (String::from_utf8_lossy(raw).into_owned(), true),
    }
}

// ---------- 界面语言 ----------

/// 每次启动端口都不同，浏览器的 localStorage 记不住，所以存成文件
fn lang_file() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(r"jsonview\lang.txt"))
}

fn parse_lang(s: &str) -> Option<&'static str> {
    ["ja", "en", "zh-CN"].into_iter().find(|l| *l == s.trim())
}

/// 用户选择的语言，默认日文
fn lang() -> &'static str {
    lang_file()
        .and_then(|f| std::fs::read_to_string(f).ok())
        .and_then(|s| parse_lang(&s))
        .unwrap_or("ja")
}

fn save_lang(lang: &str) -> std::io::Result<()> {
    let f = lang_file().ok_or(std::io::ErrorKind::NotFound)?;
    std::fs::create_dir_all(f.parent().unwrap_or(&f))?;
    std::fs::write(f, lang)
}

fn tr(ja: &'static str, en: &'static str, zh: &'static str) -> &'static str {
    match lang() {
        "en" => en,
        "zh-CN" => zh,
        _ => ja,
    }
}

// ---------- 小工具 ----------

fn new_token() -> String {
    let mut buf = [0u8; 16];
    getrandom::getrandom(&mut buf).expect("无法获取随机数");
    buf.iter().map(|b| format!("{b:02x}")).collect()
}

/// 固定时间比较，避免按时间差猜令牌
fn token_eq(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn query_param<'a>(query: &'a str, key: &str) -> &'a str {
    query
        .split('&')
        .filter_map(|kv| kv.split_once('='))
        .find(|(k, _)| *k == key)
        .map_or("", |(_, v)| v)
}

/// 去掉 canonicalize 产生的 `\\?\` 前缀，便于显示和比较
fn plain(p: PathBuf) -> PathBuf {
    let s = p.to_string_lossy();
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{rest}"))
    } else if let Some(rest) = s.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        p
    }
}

// ---------- HTTP ----------

/// 除首页外一律禁止执行脚本
fn respond(req: Request, code: u16, body: Vec<u8>, ctype: &str) {
    respond_csp(req, code, body, ctype, "script-src 'none'");
}

fn respond_csp(req: Request, code: u16, body: Vec<u8>, ctype: &str, csp: &str) {
    let resp = Response::from_data(body)
        .with_status_code(code)
        .with_header(Header::from_bytes("Content-Type", ctype).unwrap())
        .with_header(Header::from_bytes("Cache-Control", "no-store").unwrap())
        .with_header(Header::from_bytes("Content-Security-Policy", csp).unwrap())
        .with_header(Header::from_bytes("X-Content-Type-Options", "nosniff").unwrap())
        // 地址里带令牌，不能通过 Referer 泄露
        .with_header(Header::from_bytes("Referrer-Policy", "no-referrer").unwrap());
    let _ = req.respond(resp);
}

fn respond_json(req: Request, code: u16, v: Value) {
    respond(req, code, v.to_string().into_bytes(), "application/json; charset=utf-8");
}

/// 首页：把文件内容直接塞进 HTML，一次请求就能显示；只有带 nonce 的脚本能执行
fn index_html(app: &App, nonce: &str) -> Vec<u8> {
    let init = match read_file(&app.path) {
        Ok((text, lossy, m)) => file_json(app, text, lossy, m).to_string(),
        Err(_) => "null".to_string(), // 页面会再请求 /_api/file 并显示错误
    };
    // 防止内容里的 "</script>"、"<!--" 等影响脚本标签的解析
    let init = init.replace('<', "\\u003c");
    // 内容最后填入，避免内容里恰好有占位符
    VIEWER_HTML
        .replace("__NONCE__", nonce)
        .replacen("__LANG__", lang(), 1)
        .replacen("__DATA__", &init, 1)
        .into_bytes()
}

fn file_json(app: &App, text: String, lossy: bool, m: f64) -> Value {
    json!({
        "name": app.path.file_name().map(|n| n.to_string_lossy()).unwrap_or_default(),
        "path": app.path.to_string_lossy(),
        "text": text,
        "lossy": lossy,
        "mtime": m,
    })
}

fn handle(app: &App, req: Request) {
    let url = req.url().to_string();
    let (path, query) = url.split_once('?').unwrap_or((&url, ""));
    // 图标不含任何内容，浏览器请求时也不带令牌
    if path == "/favicon.ico" {
        return respond(req, 200, ICON.to_vec(), "image/x-icon");
    }
    if !token_eq(query_param(query, "t"), &app.token) {
        return respond_json(req, 403, json!({"error": "forbidden"}));
    }
    match (req.method(), path) {
        (Method::Get, "/") => {
            let nonce = new_token();
            let body = index_html(app, &nonce);
            let csp = format!(
                "default-src 'none'; script-src 'nonce-{nonce}'; style-src 'unsafe-inline'; img-src 'self'; \
                 connect-src 'self'; base-uri 'none'; form-action 'none'"
            );
            respond_csp(req, 200, body, "text/html; charset=utf-8", &csp)
        }
        (Method::Get, "/_api/file") => match read_file(&app.path) {
            Ok((text, lossy, m)) => respond_json(req, 200, file_json(app, text, lossy, m)),
            Err(e) => respond_json(req, 500, json!({"error": e.to_string()})),
        },
        (Method::Get, "/_api/ping") => {
            {
                let mut s = app.state.lock().unwrap();
                s.last_ping = Instant::now();
                s.bye_at = None;
            }
            respond_json(req, 200, json!({"mtime": mtime(&app.path)}))
        }
        (Method::Post, "/_api/lang") => match parse_lang(query_param(query, "v")).map(save_lang) {
            Some(Ok(())) => respond_json(req, 200, json!({"ok": true})),
            Some(Err(e)) => respond_json(req, 500, json!({"error": e.to_string()})),
            None => respond_json(req, 400, json!({"error": "unknown language"})),
        },
        (Method::Post, "/_api/bye") => {
            app.state.lock().unwrap().bye_at = Some(Instant::now());
            respond_json(req, 200, json!({"ok": true}))
        }
        _ => respond_json(req, 404, json!({"error": "not found"})),
    }
}

// ---------- 浏览器 ----------

fn find_browser() -> Option<PathBuf> {
    let env = |k: &str| std::env::var(k).ok().map(PathBuf::from);
    let candidates = [
        env("ProgramFiles").map(|p| p.join(r"Google\Chrome\Application\chrome.exe")),
        env("ProgramFiles(x86)").map(|p| p.join(r"Google\Chrome\Application\chrome.exe")),
        env("LocalAppData").map(|p| p.join(r"Google\Chrome\Application\chrome.exe")),
        env("ProgramFiles(x86)").map(|p| p.join(r"Microsoft\Edge\Application\msedge.exe")),
        env("ProgramFiles").map(|p| p.join(r"Microsoft\Edge\Application\msedge.exe")),
    ];
    if let Some(p) = candidates.into_iter().flatten().find(|p| p.is_file()) {
        return Some(p);
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .flat_map(|d| [d.join("chrome.exe"), d.join("msedge.exe")])
        .find(|p| p.is_file())
}

/// 精简配置的浏览器命令（不含要打开的地址）。
/// --keep-alive-for-test：关掉最后一个窗口后浏览器进程不退出，下次打开只需新开窗口（约快一倍）
fn browser_command() -> Option<Command> {
    let browser = find_browser()?;
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    // 装有 MD 预览器时共用它的浏览器配置：它开机已预热好浏览器进程，窗口能更快出现，也不多占一份内存
    let shared = local.join(r"mdview\chrome-profile");
    let profile = if shared.is_dir() { shared } else { local.join(r"jsonview\chrome-profile") };
    let mut cmd = Command::new(browser);
    cmd.arg(format!("--user-data-dir={}", profile.display())).args([
        "--keep-alive-for-test",
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-sync",
        "--disable-background-networking",
        "--disable-component-update",
        "--disable-default-apps",
        "--disable-features=Translate,OptimizationHints,MediaRouter",
        "--no-pings",
    ]);
    // 浏览器会常驻，不能继承调用方的输出管道，否则调用方会一直等
    use std::process::Stdio;
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    Some(cmd)
}

fn open_window(url: &str) {
    if let Some(mut cmd) = browser_command() {
        let _ = cmd.arg(format!("--app={url}")).arg("--window-size=1000,900").spawn();
    } else {
        let _ = Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
}

// ---------- 注册 / 卸载 ----------

fn app_name() -> &'static str {
    tr("JSON ビューア", "JSON Viewer", "JSON 预览器")
}

fn dialog(text: &str, style: u32) -> i32 {
    let w = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let (t, c) = (w(text), w(app_name()));
    unsafe { MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), style) }
}

fn message_box(text: &str, error: bool) {
    dialog(text, MB_OK | if error { MB_ICONERROR } else { MB_ICONINFORMATION });
}

/// 注册表根。测试时用 JSONVIEW_TEST_REG 指到 HKCU 下的临时子键，不碰真正的文件关联
fn reg_root() -> std::io::Result<RegKey> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    match std::env::var("JSONVIEW_TEST_REG") {
        Ok(sub) => Ok(hkcu.create_subkey(sub)?.0),
        Err(_) => Ok(hkcu),
    }
}

fn open_command(exe: &Path) -> String {
    format!("\"{}\" \"%1\"", exe.display())
}

/// 注册为 .json / .jsonl / .ndjson 的可选打开方式（仅当前用户）
fn register(exe: &Path) -> std::io::Result<()> {
    let hkcu = reg_root()?;
    let base = format!(r"Software\Classes\{PROGID}");
    hkcu.create_subkey(&base)?.0.set_value("", &tr("JSON ファイル", "JSON File", "JSON 文件"))?;
    hkcu.create_subkey(format!(r"{base}\shell\open"))?
        .0
        .set_value("FriendlyAppName", &app_name())?;
    hkcu.create_subkey(format!(r"{base}\shell\open\command"))?.0.set_value("", &open_command(exe))?;
    // 文件图标用 exe 内嵌的第一个图标（由 release.ps1 写入）
    hkcu.create_subkey(format!(r"{base}\DefaultIcon"))?
        .0
        .set_value("", &format!("{},0", exe.display()))?;
    for ext in EXTS {
        let (k, _) = hkcu.create_subkey(format!(r"Software\Classes\{ext}\OpenWithProgids"))?;
        k.set_raw_value(PROGID, &RegValue { vtype: RegType::REG_NONE, bytes: vec![] })?;
    }
    Ok(())
}

/// 命令行 --install：就地注册，不复制 exe
fn install() -> std::io::Result<String> {
    let exe = plain(std::env::current_exe()?.canonicalize()?);
    register(&exe)?;
    let cmd = open_command(&exe);
    Ok(match lang() {
        "en" => format!(
            "Registered: {cmd}\n\nOne last step (Windows does not let apps set themselves as the default):\n  \
             1. Right-click any .json file, then choose \"Open with\" > \"Choose another app\"\n  \
             2. Select \"JSON Viewer\" and click \"Always\""
        ),
        "zh-CN" => format!(
            "已注册：{cmd}\n\n最后一步（Windows 不允许程序直接改默认应用）：\n  \
             1. 右键任意 .json 文件，点“打开方式”，再点“选择其他应用”\n  \
             2. 选“JSON 预览器”，点“始终”"
        ),
        _ => format!(
            "登録しました：{cmd}\n\n最後の手順（Windows ではアプリが既定のアプリを直接変更できません）：\n  \
             1. 任意の .json ファイルを右クリックし、「プログラムから開く」→「別のプログラムを選択」をクリック\n  \
             2. 「JSON ビューア」を選び、「常に使う」をクリック"
        ),
    })
}

fn uninstall() -> &'static str {
    if let Ok(hkcu) = reg_root() {
        let _ = hkcu.delete_subkey_all(format!(r"Software\Classes\{PROGID}"));
        for ext in EXTS {
            if let Ok(k) = hkcu.open_subkey_with_flags(format!(r"Software\Classes\{ext}\OpenWithProgids"), KEY_SET_VALUE)
            {
                let _ = k.delete_value(PROGID);
            }
        }
    }
    let msg = tr(
        "「JSON ビューア」の登録を解除しました。",
        "JSON Viewer has been unregistered.",
        "已移除“JSON 预览器”的注册。",
    );
    if let Some(f) = lang_file() {
        let _ = std::fs::remove_file(f);
    }
    msg
}

// ---------- 双击 exe：安装 / 卸载 ----------

/// 还没选过语言时，同时显示日文和英文
fn tr_setup(ja: &'static str, en: &'static str, zh: &'static str) -> String {
    if lang_file().is_some_and(|f| f.is_file()) {
        tr(ja, en, zh).to_owned()
    } else {
        format!("{ja}\n\n――――――――――\n\n{en}")
    }
}

/// 双击安装时 exe 的固定位置（与 release.ps1 相同）
fn target_exe() -> std::io::Result<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA").ok_or(std::io::ErrorKind::NotFound)?;
    Ok(PathBuf::from(local).join(r"Programs\jsonview\jsonview.exe"))
}

fn is_registered(exe: &Path) -> bool {
    reg_root()
        .and_then(|r| r.open_subkey(format!(r"Software\Classes\{PROGID}\shell\open\command")))
        .and_then(|k| k.get_value::<String, _>(""))
        .is_ok_and(|v| v == open_command(exe))
}

/// 先写临时文件再替换，避免写一半；旧版窗口还开着时会失败
fn place_exe(data: &[u8], target: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(target.parent().unwrap_or(target))?;
    let tmp = target.with_extension("new");
    let r = std::fs::write(&tmp, data).and_then(|_| std::fs::rename(&tmp, target));
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r
}

/// 不带参数启动（双击 exe）
fn setup() -> std::io::Result<()> {
    let target = target_exe()?;
    let me = std::env::current_exe()?;
    let data = std::fs::read(&me)?;
    let same = std::fs::read(&target).is_ok_and(|d| d == data);

    if same && is_registered(&target) {
        let q = tr_setup(
            "JSON ビューアはインストール済みです。\n\nアンインストールしますか？",
            "JSON Viewer is already installed.\n\nDo you want to uninstall it?",
            "JSON 预览器已经安装。\n\n要卸载吗？",
        );
        if dialog(&q, MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) == IDYES {
            let done = tr_setup(
                "アンインストールしました。",
                "JSON Viewer has been uninstalled.",
                "已卸载。",
            );
            let left = tr_setup(
                "登録を解除しました。最後に、次のファイルを手動で削除してください：",
                "Unregistered. Please delete this file yourself to finish:",
                "已取消注册。最后请手动删除这个文件：",
            );
            uninstall();
            // 正在运行的 exe 删不掉自己，窗口还开着时也删不掉
            if std::fs::remove_file(&target).is_ok() {
                let _ = std::fs::remove_dir(target.parent().unwrap_or(&target)); // 只删空文件夹
                message_box(&done, false);
            } else {
                message_box(&format!("{left}\n\n{}", target.display()), false);
            }
        }
        return Ok(());
    }

    let q = tr_setup(
        "JSON ビューア @V@ をインストールしますか？（以前のバージョンがある場合は更新します）\n\n「はい」をクリックすると、次の設定を行います。管理者権限は不要です。\n・ユーザー用のプログラムフォルダーに exe をコピー\n・.json / .jsonl / .ndjson を開くプログラムの候補に登録\n\nアンインストールするときは、この exe をもう一度ダブルクリックしてください。",
        "Install JSON Viewer @V@? (An older version will be updated.)\n\nClick Yes to do the following. Administrator rights are not required.\n- Copy the exe to your user programs folder\n- Add it to the \"Open with\" choices for .json / .jsonl / .ndjson\n\nTo uninstall, double-click this exe again.",
        "要安装JSON 预览器 @V@ 吗？（已有旧版本时会更新）\n\n点“是”后会进行以下设置，不需要管理员权限：\n・把 exe 复制到当前用户的程序文件夹\n・登记为 .json / .jsonl / .ndjson 的可选打开方式\n\n要卸载时，再次双击这个 exe 即可。",
    )
    .replace("@V@", concat!("v", env!("CARGO_PKG_VERSION")));
    if dialog(&q, MB_YESNO | MB_ICONQUESTION) != IDYES {
        return Ok(());
    }
    if !same {
        place_exe(&data, &target).map_err(|e| {
            let hint = tr_setup(
                "開いているJSON ビューアのウィンドウをすべて閉じ、数秒待ってからもう一度お試しください。",
                "Close all JSON Viewer windows, wait a few seconds, and try again.",
                "请关闭所有JSON 预览器窗口，等几秒后再试。",
            );
            std::io::Error::new(e.kind(), format!("{e}\n\n{hint}"))
        })?;
    }
    register(&target)?;
    let done = tr_setup(
        "インストールしました。\n\n最後に、.json ファイルをダブルクリックで開けるようにします：\n  1. 任意の .json ファイルを右クリックし、「プログラムから開く」→「別のプログラムを選択」をクリック\n  2. 「JSON ビューア」を選び、「常に使う」をクリック\n\nダウンロードした exe は削除してかまいません。",
        "Installed.\n\nOne last step, so that double-clicking opens .json files:\n  1. Right-click any .json file, then choose \"Open with\" > \"Choose another app\"\n  2. Select \"@N@\" and click \"Always\"\n\nYou can delete the downloaded exe.",
        "安装完成。\n\n最后一步，让双击就能打开 .json 文件：\n  1. 右键任意 .json 文件，点“打开方式”，再点“选择其他应用”\n  2. 选“JSON 预览器”，点“始终”\n\n下载的 exe 可以删除。",
    );
    message_box(&done.replace("@N@", app_name()), false);
    Ok(())
}

// ---------- 入口 ----------

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("--install") => {
            let quiet = args.get(2).is_some_and(|a| a == "--quiet");
            match install() {
                Ok(_) if quiet => {}
                Err(_) if quiet => std::process::exit(1),
                Ok(msg) => message_box(&msg, false),
                Err(e) => message_box(&format!("{}{e}", tr("登録に失敗しました：", "Registration failed: ", "注册失败：")), true),
            }
            return;
        }
        Some("--uninstall") => {
            message_box(uninstall(), false);
            return;
        }
        None => {
            if let Err(e) = setup() {
                let head = tr("インストールに失敗しました：", "Installation failed: ", "安装失败：");
                message_box(&format!("{head}{e}"), true);
                std::process::exit(1);
            }
            return;
        }
        Some(_) => {}
    }

    let arg = PathBuf::from(&args[1]);
    let path = arg
        .canonicalize()
        .map(plain)
        .unwrap_or_else(|_| std::path::absolute(&arg).unwrap_or(arg));
    let server = match Server::http("127.0.0.1:0") {
        Ok(s) => s,
        Err(e) => {
            message_box(
                &format!("{}{e}", tr("ローカルサーバーを起動できません：", "Cannot start the local server: ", "无法启动本地服务：")),
                true,
            );
            std::process::exit(1);
        }
    };
    let port = server.server_addr().to_ip().map(|a| a.port()).unwrap_or(0);

    let app = Arc::new(App {
        path,
        token: new_token(),
        state: Mutex::new(Alive { last_ping: Instant::now(), bye_at: None }),
    });
    let url = format!("http://127.0.0.1:{port}/?t={}", app.token);

    // 看门狗：页面关闭或长时间没有心跳就退出
    let wd = Arc::clone(&app);
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(1));
        let s = wd.state.lock().unwrap();
        let bye = s.bye_at.is_some_and(|t| t.elapsed() > BYE_GRACE);
        if bye || s.last_ping.elapsed() > IDLE_TIMEOUT {
            std::process::exit(0);
        }
    });

    // 测试用：设置 JSONVIEW_NO_BROWSER 时不打开浏览器，只把地址输出到标准输出
    if std::env::var_os("JSONVIEW_NO_BROWSER").is_some() {
        println!("{url}");
    } else {
        open_window(&url);
    }

    for req in server.incoming_requests() {
        let app = Arc::clone(&app);
        std::thread::spawn(move || handle(&app, req));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_bom_and_utf16() {
        let le: Vec<u8> = [0xFF, 0xFE].into_iter().chain("{\"键\":1}".encode_utf16().flat_map(u16::to_le_bytes)).collect();
        let be: Vec<u8> = [0xFE, 0xFF].into_iter().chain("{\"键\":1}".encode_utf16().flat_map(u16::to_be_bytes)).collect();
        for raw in [&le[..], &be[..], "\u{feff}{\"键\":1}".as_bytes(), "{\"键\":1}".as_bytes()] {
            assert_eq!(decode(raw), ("{\"键\":1}".to_string(), false));
        }
        assert!(decode(b"\"\x82\xa0\"").1); // Shift-JIS
    }

    #[test]
    fn only_known_languages() {
        assert_eq!(parse_lang("zh-CN\n"), Some("zh-CN"));
        assert_eq!(parse_lang("fr"), None);
    }

    #[test]
    fn token_is_compared_exactly() {
        assert!(token_eq("abc", "abc"));
        assert!(!token_eq("", "abc"));
        assert_eq!(query_param("a=1&t=xyz", "t"), "xyz");
        assert_eq!(query_param("a=1", "t"), "");
    }
}
