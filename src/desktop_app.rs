use tao::dpi::{LogicalSize, PhysicalSize, PhysicalPosition};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;
use wry::{Rect, WebViewBuilder};
use crate::tabs::normalize_input;

enum Message {
    Command(String),
    Loaded(String),
}

const TOOLBAR: &str = r#"<!doctype html><html><head><meta charset="utf-8">
<style>
*{box-sizing:border-box}body{margin:0;background:#21242b;color:#edebe6;font:14px system-ui}
form{height:52px;display:flex;align-items:center;gap:8px;padding:8px}
button,input{font:inherit;color:inherit;background:#282c35;border:1px solid #464d5c;border-radius:6px;padding:8px}
input{flex:1;min-width:0}button{cursor:pointer}
</style></head><body><form id="nav">
<button type="button" onclick="send('back')">←</button>
<button type="button" onclick="send('forward')">→</button>
<button type="button" onclick="send('reload')">↻</button>
<input id="address" aria-label="Address or search" placeholder="Address or search">
<button>Go</button></form><script>
function send(s){window.ipc.postMessage(s)}
document.getElementById('nav').onsubmit=e=>{e.preventDefault();send('url:'+document.getElementById('address').value)};
function showUrl(s){document.getElementById('address').value=s}
</script></body></html>"#;

fn bounds(size: PhysicalSize<u32>, scale: f64) -> (Rect, Rect) {
    let h = ((52.0 * scale).round() as u32).min(size.height);
    (Rect { position: PhysicalPosition::new(0, 0).into(), size: PhysicalSize::new(size.width.max(1), h.max(1)).into() },
     Rect { position: PhysicalPosition::new(0, h as i32).into(), size: PhysicalSize::new(size.width.max(1), size.height.saturating_sub(h).max(1)).into() })
}

pub fn main() {
    let event_loop = EventLoopBuilder::<Message>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let window = WindowBuilder::new().with_title("RustBrow")
        .with_inner_size(LogicalSize::new(1280.0, 800.0)).build(&event_loop).expect("create window");
    let (bar, page) = bounds(window.inner_size(), window.scale_factor());
    let p = proxy.clone();
    let toolbar = WebViewBuilder::new().with_bounds(bar).with_html(TOOLBAR)
        .with_ipc_handler(move |req| { let _ = p.send_event(Message::Command(req.body().clone())); })
        .build_as_child(&window).expect("create toolbar");
    let p = proxy.clone();
    let view = WebViewBuilder::new().with_bounds(page).with_url("https://duckduckgo.com")
        .with_on_page_load_handler(move |_, url| { let _ = p.send_event(Message::Loaded(url)); })
        .build_as_child(&window).expect("create browser view");
    event_loop.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *flow = ControlFlow::Exit,
            Event::WindowEvent { event: WindowEvent::Resized(size), .. } => {
                let (bar, page) = bounds(size, window.scale_factor());
                let _ = toolbar.set_bounds(bar);
                let _ = view.set_bounds(page);
            }
            Event::UserEvent(Message::Loaded(url)) => {
                if let Ok(s) = serde_json::to_string(&url) {
                    let _ = toolbar.evaluate_script(&format!("showUrl({s})"));
                }
            }
            Event::UserEvent(Message::Command(cmd)) => {
                if let Some(raw) = cmd.strip_prefix("url:") {
                    if let Ok(url) = normalize_input(raw) { let _ = view.load_url(&url); }
                } else {
                    let script = match cmd.as_str() {
                        "back" => "history.back()", "forward" => "history.forward()",
                        "reload" => "location.reload()", _ => "",
                    };
                    if !script.is_empty() { let _ = view.evaluate_script(script); }
                }
            }
            _ => {}
        }
    });
}
