use aihack_runtime::adapter::protocol::{Host, Reply, Request};
use futures_channel::oneshot;
use std::{
    path::PathBuf,
    sync::mpsc::{self, SyncSender, TrySendError},
};
use tauri::{ipc::InvokeBody, Manager, Runtime, State, WebviewWindow, WebviewWindowBuilder};

type Job = (Request, oneshot::Sender<Reply>);
pub struct DesktopState(SyncSender<Job>);
impl DesktopState {
    fn start(dir: PathBuf) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::sync_channel::<Job>(1);
        std::thread::Builder::new()
            .name("aihack-session".into())
            .spawn(move || {
                let Ok(mut host) = Host::open(&dir) else {
                    return;
                };
                for (request, answer) in rx {
                    let _ = answer.send(host.handle(request));
                }
            })?;
        Ok(Self(tx))
    }
    fn enqueue(&self, req: Request) -> Result<oneshot::Receiver<Reply>, &'static str> {
        let (send, receive) = oneshot::channel();
        self.0.try_send((req, send)).map_err(|err| match err {
            TrySendError::Full(_) => "Busy",
            TrySendError::Disconnected(_) => "Unavailable",
        })?;
        Ok(receive)
    }
}

fn local(url: &tauri::Url) -> bool {
    matches!(
        (url.scheme(), url.host_str()),
        ("http", Some("tauri.localhost")) | ("tauri", Some("localhost"))
    ) && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && matches!(url.path(), "/" | "/index.html")
        && url.query().is_none()
        && url.fragment().is_none()
}
fn admit<R: Runtime, T: serde::de::DeserializeOwned>(
    window: &WebviewWindow<R>,
    body: &InvokeBody,
) -> Result<T, &'static str> {
    if window.label() != "main" || !window.url().is_ok_and(|url| local(&url)) {
        return Err("Forbidden");
    }
    let InvokeBody::Json(value) = body else {
        return Err("InvalidRequest");
    };
    if !value.is_object() {
        return Err("InvalidRequest");
    }
    // 정규 JSON 본문 기준. 사용자 입력은 오류에 반사하지 않는다.
    let mut buffer = [0u8; 4096];
    serde_json::to_writer(&mut buffer[..], value).map_err(|_| "TooLarge")?;
    T::deserialize(value).map_err(|_| "InvalidRequest")
}
#[tauri::command]
async fn game_view<R: Runtime>(
    window: WebviewWindow<R>,
    state: State<'_, DesktopState>,
    request: tauri::ipc::Request<'_>,
) -> Result<Reply, &'static str> {
    let job = Request::View(admit(&window, request.body())?);
    state.enqueue(job)?.await.map_err(|_| "Unavailable")
}
#[tauri::command]
async fn game_new<R: Runtime>(
    window: WebviewWindow<R>,
    state: State<'_, DesktopState>,
    request: tauri::ipc::Request<'_>,
) -> Result<Reply, &'static str> {
    let job = Request::New(admit(&window, request.body())?);
    state.enqueue(job)?.await.map_err(|_| "Unavailable")
}
#[tauri::command]
async fn game_submit<R: Runtime>(
    window: WebviewWindow<R>,
    state: State<'_, DesktopState>,
    request: tauri::ipc::Request<'_>,
) -> Result<Reply, &'static str> {
    use aihack_runtime::adapter::protocol::Submission;
    let job = match admit(&window, request.body())? {
        Submission::Standard(r) => Request::Submit(r),
        Submission::Directory(r) => Request::Directory(r),
    };
    state.enqueue(job)?.await.map_err(|_| "Unavailable")
}
#[tauri::command]
async fn game_save<R: Runtime>(
    window: WebviewWindow<R>,
    state: State<'_, DesktopState>,
    request: tauri::ipc::Request<'_>,
) -> Result<Reply, &'static str> {
    let job = Request::Save(admit(&window, request.body())?);
    state.enqueue(job)?.await.map_err(|_| "Unavailable")
}
#[tauri::command]
async fn game_load<R: Runtime>(
    window: WebviewWindow<R>,
    state: State<'_, DesktopState>,
    request: tauri::ipc::Request<'_>,
) -> Result<Reply, &'static str> {
    let job = Request::Load(admit(&window, request.body())?);
    state.enqueue(job)?.await.map_err(|_| "Unavailable")
}
#[tauri::command]
async fn game_close<R: Runtime>(
    window: WebviewWindow<R>,
    state: State<'_, DesktopState>,
    request: tauri::ipc::Request<'_>,
) -> Result<Reply, &'static str> {
    let job = Request::Close(admit(&window, request.body())?);
    state.enqueue(job)?.await.map_err(|_| "Unavailable")
}

fn configure<R: Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![
        game_view,
        game_new,
        game_submit,
        game_save,
        game_load,
        game_close
    ])
}
fn startup_error() -> ! {
    let message = "AIHack Desktop could not start. Check the save directory and startup arguments. Install or repair Microsoft Edge WebView2 Runtime, then retry. Offline, use the Evergreen Standalone Installer (x64) or play AIHack Classic.";
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
        let text: Vec<_> = message.encode_utf16().chain([0]).collect();
        // WebView 초기화가 실패해도 런타임 없이 읽을 수 있는 네이티브 안내를 남긴다.
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                windows_sys::core::w!("AIHack Desktop"),
                MB_ICONERROR | MB_OK,
            );
        }
    }
    eprintln!("{message}");
    std::process::exit(1)
}
fn setup_desktop(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let directory = match (args.next(), args.next(), args.next()) {
        (None, None, None) => app.path().app_local_data_dir()?.join("saves"),
        (Some(flag), Some(dir), None) if flag == "--save-dir" && !dir.is_empty() => {
            PathBuf::from(dir)
        }
        _ => return Err("Invalid arguments".into()),
    };
    app.manage(DesktopState::start(directory)?);
    WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::App("index.html".into()))
        .title("AIHack")
        .inner_size(1360., 860.)
        .min_inner_size(640., 480.)
        .center()
        .on_navigation(local)
        .build()?;
    Ok(())
}
pub fn run() {
    #[cfg(windows)]
    if tauri::webview_version().is_err() {
        startup_error();
    }
    let result = configure(tauri::Builder::default())
        .setup(|app| {
            // Tauri는 Ready 단계의 setup 오류를 panic으로 바꾼다.
            // 런타임이 등록됐어도 WebView 생성이 실패하면 네이티브 안내로 종료한다.
            if setup_desktop(app).is_err() {
                startup_error();
            }
            Ok(())
        })
        .run(tauri::generate_context!());
    if result.is_err() {
        startup_error();
    }
}

#[cfg(test)]
mod tests;
