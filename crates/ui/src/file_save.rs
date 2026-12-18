//! Handing generated documents to the host that runs the interface.
//!
//! The desktop host writes the bytes to the path the user typed. A browser cannot write arbitrary
//! paths, so the web host hands the same bytes to a `Blob` download and lets the browser place the
//! file in the download folder — the closest equivalent to the reference's `window.print()`. The
//! same split applies to a prepared `mailto:` draft: the browser opens it in the mail handler, the
//! desktop host has no URL handler, so the caller falls back to copying the draft.

/// Writes `name` with `bytes` and reports the location the host used.
pub fn save_document(name: &str, bytes: &[u8]) -> Result<String, String> {
    save_document_typed(name, bytes, "")
}

/// Writes `name` with `bytes` and the browser MIME type the reference passes to `Blob`.
///
/// Desktop hosts ignore the type: a file on disk has no MIME header.
pub fn save_document_typed(name: &str, bytes: &[u8], mime: &str) -> Result<String, String> {
    #[cfg(target_arch = "wasm32")]
    {
        download(file_name(name), bytes, mime)?;
        Ok(file_name(name).to_string())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = mime;
        std::fs::write(name, bytes).map_err(|error| error.to_string())?;
        Ok(name.to_string())
    }
}

/// Opens a prepared `mailto:` draft in the host's default handler.
///
/// Returns `false` when the host has no URL handler (desktop shells) so the caller can copy the
/// draft instead of pretending it was handed over.
pub fn open_mail_draft(url: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        match web_sys::window() {
            Some(window) => window.open_with_url_and_target(url, "_blank").is_ok(),
            None => false,
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = url;
        false
    }
}

/// Last path segment of a requested target, the name a download can carry.
#[cfg(target_arch = "wasm32")]
fn file_name(name: &str) -> &str {
    name.rsplit(['/', '\\']).next().unwrap_or(name)
}

#[cfg(target_arch = "wasm32")]
fn download(name: &str, bytes: &[u8], mime: &str) -> Result<(), String> {
    use wasm_bindgen::JsCast;

    let window = web_sys::window().ok_or("no window")?;
    let document = window.document().ok_or("no document")?;
    let parts = js_sys::Array::new();
    parts.push(&js_sys::Uint8Array::from(bytes));
    let properties = web_sys::BlobPropertyBag::new();
    properties.set_type(mime);
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &properties)
        .map_err(|_| "blob")?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(|_| "object url")?;
    let anchor = document
        .create_element("a")
        .map_err(|_| "anchor")?
        .dyn_into::<web_sys::HtmlAnchorElement>()
        .map_err(|_| "anchor")?;
    anchor.set_href(&url);
    anchor.set_download(name);
    if let Some(body) = document.body() {
        let _ = body.append_child(anchor.as_ref());
    }
    anchor.click();
    anchor.remove();
    web_sys::Url::revoke_object_url(&url).ok();
    Ok(())
}
