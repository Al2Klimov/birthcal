use crate::curl;
use std::ffi::{CStr, CString, c_char, c_long, c_void};

extern "C" fn write_cb(
    ptr: *mut c_char,
    size: usize,
    nmemb: usize,
    userdata: *mut c_void,
) -> usize {
    let n = size.saturating_mul(nmemb);
    // SAFETY: curl passes a valid buffer of n bytes; userdata is the Vec set in get().
    unsafe {
        let buf = &mut *(userdata as *mut Vec<u8>);
        buf.extend_from_slice(std::slice::from_raw_parts(ptr as *const u8, n));
    }
    n
}

fn strerror(code: curl::CURLcode) -> String {
    // SAFETY: curl_easy_strerror returns a static NUL-terminated string.
    unsafe { CStr::from_ptr(curl::curl_easy_strerror(code)) }
        .to_string_lossy()
        .into_owned()
}

pub(crate) fn get(url: &str) -> Result<Vec<u8>, String> {
    let url = CString::new(url).map_err(|err| err.to_string())?;
    let protocols = CString::new("http,https").unwrap();
    let mut body: Vec<u8> = Vec::new();

    // SAFETY: the handle is used only here and cleaned up on every path;
    // all pointers passed to curl outlive curl_easy_perform.
    unsafe {
        let easy = curl::curl_easy_init();
        if easy.is_null() {
            return Err("curl_easy_init failed".to_string());
        }

        let mut code = curl::curl_easy_setopt(easy, curl::CURLOPT_URL, url.as_ptr());
        let opts: [(curl::CURLoption, c_long); 3] = [
            (curl::CURLOPT_FOLLOWLOCATION, 1),
            (curl::CURLOPT_FAILONERROR, 1),
            (curl::CURLOPT_NOSIGNAL, 1),
        ];
        for (opt, val) in opts {
            if code == curl::CURLE_OK {
                code = curl::curl_easy_setopt(easy, opt, val);
            }
        }
        if code == curl::CURLE_OK {
            code = curl::curl_easy_setopt(easy, curl::CURLOPT_PROTOCOLS_STR, protocols.as_ptr());
        }
        if code == curl::CURLE_OK {
            code = curl::curl_easy_setopt(
                easy,
                curl::CURLOPT_WRITEFUNCTION,
                write_cb as extern "C" fn(*mut c_char, usize, usize, *mut c_void) -> usize,
            );
        }
        if code == curl::CURLE_OK {
            code = curl::curl_easy_setopt(
                easy,
                curl::CURLOPT_WRITEDATA,
                &mut body as *mut Vec<u8> as *mut c_void,
            );
        }
        if code == curl::CURLE_OK {
            code = curl::curl_easy_perform(easy);
        }

        curl::curl_easy_cleanup(easy);

        if code == curl::CURLE_OK {
            Ok(body)
        } else {
            Err(strerror(code))
        }
    }
}
