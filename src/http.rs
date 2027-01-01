use std::ffi::c_void;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders,
    WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption,
    WinHttpSetTimeouts, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_DECOMPRESSION_FLAG_DEFLATE,
    WINHTTP_DECOMPRESSION_FLAG_GZIP, WINHTTP_FLAG_SECURE, WINHTTP_OPEN_REQUEST_FLAGS, WINHTTP_OPTION_DECOMPRESSION,
    WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS,
    WINHTTP_QUERY_CONTENT_LENGTH, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
};

struct WinHttpHandle(*mut c_void);

impl Drop for WinHttpHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

/// Performs an HTTPS/HTTP GET using Windows 11's built-in `winhttp.dll` (native Schannel TLS,
/// system root certificates, system proxy, automatic gzip/deflate, and redirect following)
/// with ZERO bundled TLS/crypto crate bloat.
pub fn get_text(
    url_str: &str,
    user_agent: &str,
    extra_headers: Option<&str>,
    timeout_ms: i32,
) -> Result<String, String> {
    let mut out = Vec::with_capacity(8192);
    get_streaming(url_str, user_agent, extra_headers, timeout_ms, |chunk, _| {
        out.extend_from_slice(chunk);
        Ok(())
    })?;
    String::from_utf8(out).map_err(|_| "Invalid UTF-8 response".to_string())
}

/// Streams an HTTPS/HTTP GET response body in 64 KB chunks via Windows `winhttp.dll`.
/// Passes `(chunk, total_content_length_or_0)` to `on_chunk` and returns total bytes received.
pub fn get_streaming<F>(
    url_str: &str,
    user_agent: &str,
    extra_headers: Option<&str>,
    timeout_ms: i32,
    mut on_chunk: F,
) -> Result<u64, String>
where
    F: FnMut(&[u8], u64) -> Result<(), String>,
{
    let parsed = url::Url::parse(url_str).map_err(|_| "Invalid URL".to_string())?;
    let is_https = parsed.scheme().eq_ignore_ascii_case("https");
    let host = parsed
        .host_str()
        .ok_or_else(|| "Missing host".to_string())?;
    let port = parsed
        .port_or_known_default()
        .unwrap_or(if is_https { 443 } else { 80 });
    let mut path_and_query = parsed.path().to_string();
    if path_and_query.is_empty() {
        path_and_query.push('/');
    }
    if let Some(q) = parsed.query() {
        path_and_query.push('?');
        path_and_query.push_str(q);
    }

    unsafe {
        let ua_h = HSTRING::from(user_agent);
        let session_raw = WinHttpOpen(
            &ua_h,
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session_raw.is_null() {
            return Err("WinHttpOpen failed".to_string());
        }
        let session = WinHttpHandle(session_raw);
        let _ = WinHttpSetTimeouts(session.0, timeout_ms, timeout_ms, timeout_ms, timeout_ms);

        // Enable transparent gzip/deflate decompression and automatic HTTPS redirects
        let decomp: u32 = WINHTTP_DECOMPRESSION_FLAG_GZIP | WINHTTP_DECOMPRESSION_FLAG_DEFLATE;
        let _ = WinHttpSetOption(
            Some(session.0),
            WINHTTP_OPTION_DECOMPRESSION,
            Some(&decomp.to_ne_bytes()),
        );
        let redir: u32 = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        let _ = WinHttpSetOption(
            Some(session.0),
            WINHTTP_OPTION_REDIRECT_POLICY,
            Some(&redir.to_ne_bytes()),
        );

        let host_h = HSTRING::from(host);
        let conn_raw = WinHttpConnect(session.0, &host_h, port, 0);
        if conn_raw.is_null() {
            return Err("WinHttpConnect failed".to_string());
        }
        let conn = WinHttpHandle(conn_raw);

        let path_h = HSTRING::from(path_and_query);
        let flags = if is_https {
            WINHTTP_FLAG_SECURE
        } else {
            WINHTTP_OPEN_REQUEST_FLAGS(0)
        };
        let req_raw = WinHttpOpenRequest(
            conn.0,
            w!("GET"),
            &path_h,
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            flags,
        );
        if req_raw.is_null() {
            return Err("WinHttpOpenRequest failed".to_string());
        }
        let req = WinHttpHandle(req_raw);

        let headers_wide: Option<Vec<u16>> = extra_headers.map(|h| h.encode_utf16().collect());
        WinHttpSendRequest(
            req.0,
            headers_wide.as_deref(),
            None,
            0,
            0,
            0,
        )
        .map_err(|_| "Request failed (offline?)".to_string())?;

        WinHttpReceiveResponse(req.0, std::ptr::null_mut())
            .map_err(|_| "No response from server".to_string())?;

        let mut status_code: u32 = 0;
        let mut status_len = std::mem::size_of::<u32>() as u32;
        let _ = WinHttpQueryHeaders(
            req.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut status_code as *mut u32 as *mut c_void),
            &mut status_len,
            std::ptr::null_mut(),
        );
        if !(200..300).contains(&status_code) {
            return Err(format!("HTTP {}", status_code));
        }

        let mut content_len_buf = [0u16; 32];
        let mut cl_bytes = (content_len_buf.len() * 2) as u32;
        let total_bytes: u64 = if WinHttpQueryHeaders(
            req.0,
            WINHTTP_QUERY_CONTENT_LENGTH,
            PCWSTR::null(),
            Some(content_len_buf.as_mut_ptr() as *mut c_void),
            &mut cl_bytes,
            std::ptr::null_mut(),
        )
        .is_ok()
        {
            let chars = (cl_bytes as usize / 2).min(content_len_buf.len());
            String::from_utf16_lossy(&content_len_buf[..chars])
                .trim_matches('\0')
                .trim()
                .parse::<u64>()
                .unwrap_or(0)
        } else {
            0
        };

        let mut buf = [0u8; 65536];
        let mut total_read: u64 = 0;
        loop {
            let mut bytes_read: u32 = 0;
            WinHttpReadData(
                req.0,
                buf.as_mut_ptr() as *mut c_void,
                buf.len() as u32,
                &mut bytes_read,
            )
            .map_err(|_| "Download interrupted".to_string())?;
            if bytes_read == 0 {
                break;
            }
            total_read += bytes_read as u64;
            on_chunk(&buf[..bytes_read as usize], total_bytes)?;
        }

        Ok(total_read)
    }
}
