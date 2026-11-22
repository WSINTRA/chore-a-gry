//! Downloads the shipped models and atlases (`game/assets/*`, served as `assets/` beside the
//! page) so that they are cached by the browser and not compiled into the wasm.
use std::cell::RefCell;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{spawn_local, JsFuture};

thread_local! {
    static INBOX: RefCell<Vec<(String, Result<Vec<u8>, String>)>> = const { RefCell::new(Vec::new()) };
}

async fn get(url: &str) -> Result<Vec<u8>, String> {
    let err = |e: wasm_bindgen::JsValue| format!("{url}: {e:?}");
    let win = web_sys::window().ok_or("no window")?;
    let resp: web_sys::Response = JsFuture::from(win.fetch_with_str(url)).await.map_err(err)?.dyn_into().map_err(err)?;
    if !resp.ok() {
        return Err(format!("{url}: HTTP {}", resp.status()));
    }
    let buf = JsFuture::from(resp.array_buffer().map_err(err)?).await.map_err(err)?;
    Ok(js_sys::Uint8Array::new(&buf).to_vec())
}

/// Starts downloading a file (a path beside the page, `assets/<name>`); the bytes turn up in
/// `arrived` under the same path some frames later.
pub fn fetch(file: String) {
    spawn_local(async move {
        let r = get(&file).await;
        INBOX.with(|b| b.borrow_mut().push((file, r)));
    });
}

/// Files that have finished downloading (or failed) since the last call.
pub fn arrived() -> Vec<(String, Result<Vec<u8>, String>)> {
    INBOX.with(|b| std::mem::take(&mut *b.borrow_mut()))
}
