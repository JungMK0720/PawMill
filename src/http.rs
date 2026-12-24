/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 업데이트 파일 내려받기(WinHTTP)
 *
 * `--update`로 실행된 짧은 프로세스에서만 쓴다.
 */

use crate::{crypto::dll, system::wide};
use std::{
    io::Write,
    mem::size_of,
    ptr::{null, null_mut},
};
use windows_sys::Win32::Networking::WinHttp::*;

type Handle = *mut core::ffi::c_void;

dll! { WinHttp, "winhttp.dll",
    fn WinHttpOpen(*const u16, u32, *const u16, *const u16, u32) -> Handle;
    fn WinHttpSetOption(Handle, u32, *const u32, u32) -> i32;
    fn WinHttpSetTimeouts(Handle, i32, i32, i32, i32) -> i32;
    fn WinHttpConnect(Handle, *const u16, u16, u32) -> Handle;
    fn WinHttpOpenRequest(Handle, *const u16, *const u16, *const u16, *const u16, Handle, u32) -> Handle;
    fn WinHttpSendRequest(Handle, *const u16, u32, Handle, u32, u32, usize) -> i32;
    fn WinHttpReceiveResponse(Handle, Handle) -> i32;
    fn WinHttpQueryHeaders(Handle, u32, *const u16, *mut u32, *mut u32, *mut u32) -> i32;
    fn WinHttpQueryOption(Handle, u32, *mut u16, *mut u32) -> i32;
    fn WinHttpReadData(Handle, *mut u8, u32, *mut u32) -> i32;
    fn WinHttpCloseHandle(Handle) -> i32;
}

/// 파일을 받을 곳. `base`는 `/`로 끝난다.
pub struct Server {
    pub host: String,
    pub port: u16,
    pub base: String,
    pub https: bool,
}

impl Server {
    #[cfg(not(feature = "update-test"))]
    pub fn release() -> Option<Server> {
        Some(Server {
            host: "github.com".into(),
            port: 443,
            base: "/JungMK0720/PawMill/releases/latest/download/".into(),
            https: true,
        })
    }

    /// 시험용 빌드는 환경 변수로 정한 이 PC의 포트에서만 받는다.
    #[cfg(feature = "update-test")]
    pub fn release() -> Option<Server> {
        let port = std::env::var("PAWMILL_TEST_PORT").ok()?.parse().ok()?;
        Some(Server { host: "127.0.0.1".into(), port, base: "/".into(), https: false })
    }

    /// `limit` 바이트를 넘으면 그만둔다. 실패하면 `out`에 일부만 남아 있을 수 있다.
    pub fn get(&self, name: &str, limit: u64, out: &mut dyn Write) -> Option<()> {
        let h = WinHttp::load()?;
        let mut open = Handles { close: h.WinHttpCloseHandle, list: vec![] };
        let set = |to, option, value: u32| unsafe {
            (h.WinHttpSetOption)(to, option, &value, size_of::<u32>() as u32) != 0
        };
        unsafe {
            let agent = wide("PawMill");
            let proxy = WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY;
            let session = open.add((h.WinHttpOpen)(agent.as_ptr(), proxy, null(), null(), 0))?;
            let (tls2, tls3) = (WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2, WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3);
            // TLS 1.3을 모르는 Windows 10에서는 1.2만 쓴다
            if !set(session, WINHTTP_OPTION_SECURE_PROTOCOLS, tls2 | tls3)
                && !set(session, WINHTTP_OPTION_SECURE_PROTOCOLS, tls2)
            {
                return None;
            }
            (h.WinHttpSetTimeouts)(session, 10_000, 10_000, 15_000, 30_000);
            let host = wide(&self.host);
            let connection = open.add((h.WinHttpConnect)(session, host.as_ptr(), self.port, 0))?;
            let (verb, path) = (wide("GET"), wide(&format!("{}{name}", self.base)));
            let flags = if self.https { WINHTTP_FLAG_SECURE } else { 0 };
            let request = open.add((h.WinHttpOpenRequest)(
                connection,
                verb.as_ptr(),
                path.as_ptr(),
                null(),
                null(),
                null_mut(),
                flags,
            ))?;
            let https_only = WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP;
            // 쿠키를 주고받지 않고 Windows 로그인 정보도 보내지 않는다
            let off = WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION;
            let mut status = 0u32;
            let mut size = size_of::<u32>() as u32;
            let query = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
            if !set(request, WINHTTP_OPTION_REDIRECT_POLICY, https_only)
                || !set(request, WINHTTP_OPTION_DISABLE_FEATURE, off)
                || (h.WinHttpSendRequest)(request, null(), 0, null_mut(), 0, 0, 0) == 0
                || (h.WinHttpReceiveResponse)(request, null_mut()) == 0
                || (h.WinHttpQueryHeaders)(request, query, null(), &mut status, &mut size, null_mut()) == 0
                || status != 200
            {
                return None;
            }
            if self.https {
                // GitHub는 다른 주소로 넘겨 준다. 마지막 주소도 HTTPS인지 확인한다
                let mut url = vec![0u16; 8192];
                let mut size = size_of_val(&url[..]) as u32;
                let ok = (h.WinHttpQueryOption)(request, WINHTTP_OPTION_URL, url.as_mut_ptr(), &mut size);
                if ok == 0 || !String::from_utf16_lossy(&url).starts_with("https://") {
                    return None;
                }
            }
            let mut buf = vec![0u8; 64 << 10];
            let mut total = 0;
            loop {
                let mut n = 0;
                if (h.WinHttpReadData)(request, buf.as_mut_ptr(), buf.len() as u32, &mut n) == 0 {
                    return None;
                }
                if n == 0 {
                    return Some(());
                }
                total += n as u64;
                if total > limit {
                    return None;
                }
                out.write_all(&buf[..n as usize]).ok()?;
            }
        }
    }
}

/// 연 순서의 반대로 닫는다.
struct Handles {
    close: unsafe extern "system" fn(Handle) -> i32,
    list: Vec<Handle>,
}

impl Handles {
    fn add(&mut self, handle: Handle) -> Option<Handle> {
        (!handle.is_null()).then(|| {
            self.list.push(handle);
            handle
        })
    }
}

impl Drop for Handles {
    fn drop(&mut self) {
        while let Some(h) = self.list.pop() {
            unsafe { (self.close)(h) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 인터넷이 필요하다: `cargo test -- --ignored`
    #[test]
    #[ignore]
    fn downloads_over_https_with_redirect() {
        let at =
            |host: &str, base: &str, port| Server { host: host.into(), port, base: base.into(), https: true };
        let github = at("github.com", "/JungMK0720/PawMill/raw/main/", 443);
        let mut out = vec![];
        assert!(github.get("rustfmt.toml", 1000, &mut out).is_some());
        assert!(String::from_utf8(out).unwrap().contains("max_width"));
        assert!(github.get("rustfmt.toml", 10, &mut vec![]).is_none(), "크기 초과");
        assert!(github.get("no-such-file", 1000, &mut vec![]).is_none(), "404");
        assert!(at("github.com", "/", 80).get("", 1 << 20, &mut vec![]).is_none(), "TLS가 아닌 포트");
    }
}
