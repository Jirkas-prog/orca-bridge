//! Uses an invisible private host, synthetic readings and a separate user data folder.
use super::*;

use std::time::{Duration, Instant};
use windows::core::w;
use windows::Win32::Foundation::HGLOBAL;

thread_local! {
    static REPLIES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}
fn receive(s: &str) -> Option<u32> {
    REPLIES.with_borrow_mut(|v| v.push(s.to_string()));
    None
}

unsafe fn pump(done: impl Fn() -> bool) {
    let until = Instant::now() + Duration::from_secs(16);
    while !done() {
        let mut msg = MSG::default();
        while PeekMessageW(&mut msg, HWND::default(), 0, 0, PM_REMOVE).as_bool() {
            assert_ne!(msg.wParam.0, FAILED as usize, "renderer failure");
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        assert!(!fallback_active(), "WebView2 unavailable");
        assert!(Instant::now() < until, "timed out waiting for WebView2");
        std::thread::sleep(Duration::from_millis(5));
    }
}

unsafe fn capture(name: &str) {
    let Some(dir) = std::env::var_os("APP_CAPTURE") else {
        return;
    };
    let stream = StructuredStorage::CreateStreamOnHGlobal(HGLOBAL::default(), true).unwrap();
    let done = Rc::new(Cell::new(None));
    let finished = done.clone();
    controller()
        .unwrap()
        .CoreWebView2()
        .unwrap()
        .CapturePreview(
            COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
            &stream,
            &CapturePreviewCompletedHandler::create(Box::new(move |result| {
                finished.set(Some(result.is_ok()));
                Ok(())
            })),
        )
        .unwrap();
    pump(|| done.get().is_some());
    assert_eq!(done.get(), Some(true));
    let mut len = 0;
    stream.Seek(0, STREAM_SEEK_END, Some(&mut len)).unwrap();
    stream.Seek(0, STREAM_SEEK_SET, None).unwrap();
    let mut png = vec![0; len as usize];
    stream
        .Read(png.as_mut_ptr().cast(), len as u32, None)
        .ok()
        .unwrap();
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{name}.png")), png).unwrap();
}

pub(crate) fn check(document: String, cases: Vec<serde_json::Value>) {
    let _sta = Apartment::enter();
    let dir = std::env::temp_dir().join(format!("cards-qa-{}", std::process::id()));
    let doc=document.replace("</body>",r#"<script>
    window.addEventListener('error',e=>chrome.webview.postMessage("error "+e.message+" "+e.lineno))
    chrome.webview.addEventListener('message',()=>requestAnimationFrame(()=>requestAnimationFrame(()=>{
       const main=document.querySelector("main");
       if(!main || !main.querySelector("h1")) throw Error("No page");
       for(const el of document.querySelectorAll("main, .app, .card, .tile, .bar, .workspace, .headline")){
          if(el.scrollWidth>el.clientWidth+3)throw Error(el.className+' overflow '+el.scrollWidth+'/'+el.clientWidth);
       }
       for(const a of document.getAnimations()){if(a.effect?.getTiming().iterations===1)a.finish()}
       if(!document.querySelector("nav button"))throw Error("No sidebar");
       chrome.webview.postMessage("ok");
    })))
    </script></body>"#);
    unsafe {
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("STATIC"),
            w!("UI test"),
            WS_POPUP,
            0,
            0,
            856,
            700,
            None,
            None,
            None,
            None,
        )
        .unwrap();
        open(hwnd.0, &dir, doc.clone(), receive);
        close();
        assert!(!active());
        let dpi = windows_sys::Win32::UI::HiDpi::GetDpiForWindow(hwnd.0) as i32;
        for width in [560, 824, 1440] {
            SetWindowPos(
                hwnd,
                None,
                0,
                0,
                width * dpi / 96,
                800 * dpi / 96,
                SWP_NOACTIVATE | SWP_NOMOVE,
            )
            .unwrap();
            open(hwnd.0, &dir, doc.clone(), receive);
            pump(ready);
            for (i, s) in cases.iter().enumerate() {
                REPLIES.with_borrow_mut(|v| v.clear());
                send(s.to_string());
                pump(|| REPLIES.with_borrow(|v| !v.is_empty()));
                let got = REPLIES.take();
                assert_eq!(got[0], "ok", "page {i} width {width}: {got:?}");
                if i < 3 {
                    capture(&format!("{width}-{i}"));
                }
            }
            close();
        }
        DestroyWindow(hwnd).unwrap();
    }
}
