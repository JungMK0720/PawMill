/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 업데이트 파일의 해시와 서명 확인
 *
 * Windows 내장 암호 기능(CNG)을 쓴다. 앱 본체에 올라가지 않도록 쓸 때만 불러온다.
 */

use std::{
    fs::File,
    io::Read,
    path::Path,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{Foundation::HMODULE, Security::Cryptography::*, System::LibraryLoader::*};

/// 시스템 폴더에 있는 DLL만 불러온다.
pub fn load(file: &str) -> Option<HMODULE> {
    let file: Vec<u16> = file.encode_utf16().chain([0]).collect();
    let lib = unsafe { LoadLibraryExW(file.as_ptr(), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
    (!lib.is_null()).then_some(lib)
}

/// DLL 함수들을 담은 구조체를 만든다. 그냥 링크하면 앱이 시작될 때마다 DLL이 올라간다.
macro_rules! dll {
    ($name:ident, $file:literal, $(fn $f:ident($($t:ty),*) -> $r:ty;)*) => {
        #[allow(non_snake_case)]
        struct $name { $($f: unsafe extern "system" fn($($t),*) -> $r,)* }
        impl $name {
            #[allow(clippy::missing_transmute_annotations)]
            fn load() -> Option<$name> {
                use windows_sys::Win32::System::LibraryLoader::GetProcAddress;
                let lib = $crate::crypto::load($file)?;
                // 함수 형식은 windows-sys의 선언과 같다
                unsafe {
                    Some($name {
                        $($f: std::mem::transmute(
                            GetProcAddress(lib, concat!(stringify!($f), "\0").as_ptr())?
                        ),)*
                    })
                }
            }
        }
    };
}
#[allow(unused_imports)]
pub(crate) use dll;

type Handle = *mut core::ffi::c_void;

dll! { Bcrypt, "bcrypt.dll",
    fn BCryptCreateHash(Handle, *mut Handle, *mut u8, u32, *const u8, u32, u32) -> i32;
    fn BCryptHashData(Handle, *const u8, u32, u32) -> i32;
    fn BCryptFinishHash(Handle, *mut u8, u32, u32) -> i32;
    fn BCryptDestroyHash(Handle) -> i32;
    fn BCryptImportKeyPair(Handle, Handle, *const u16, *mut Handle, *const u8, u32, u32) -> i32;
    fn BCryptVerifySignature(Handle, *const Handle, *const u8, u32, *const u8, u32, u32) -> i32;
    fn BCryptDestroyKey(Handle) -> i32;
}

/// SHA-256. 파일도 조금씩 읽어 메모리를 적게 쓴다.
pub fn sha256(mut data: impl Read) -> Option<[u8; 32]> {
    let b = Bcrypt::load()?;
    let mut hash = null_mut();
    let mut out = [0; 32];
    let mut buf = vec![0; 64 << 10];
    unsafe {
        if (b.BCryptCreateHash)(BCRYPT_SHA256_ALG_HANDLE, &mut hash, null_mut(), 0, null(), 0, 0) != 0 {
            return None;
        }
        let ok = loop {
            match data.read(&mut buf) {
                Ok(0) => break (b.BCryptFinishHash)(hash, out.as_mut_ptr(), 32, 0) == 0,
                Ok(n) if (b.BCryptHashData)(hash, buf.as_ptr(), n as u32, 0) == 0 => {}
                _ => break false,
            }
        };
        (b.BCryptDestroyHash)(hash);
        ok.then_some(out)
    }
}

pub fn sha256_file(path: &Path) -> Option<[u8; 32]> {
    sha256(File::open(path).ok()?)
}

/// `data`에 대한 ECDSA P-256 서명이 공개 키와 맞는지
pub fn verify(key: &[u8; 64], data: &[u8], signature: &[u8]) -> bool {
    let (Some(b), Some(hash)) = (Bcrypt::load(), sha256(data)) else { return false };
    if signature.len() != 64 {
        return false;
    }
    let mut blob = Vec::with_capacity(72);
    blob.extend(BCRYPT_ECDSA_PUBLIC_P256_MAGIC.to_le_bytes());
    blob.extend(32u32.to_le_bytes());
    blob.extend(key);
    let mut handle = null_mut();
    unsafe {
        let (alg, kind) = (BCRYPT_ECDSA_P256_ALG_HANDLE, BCRYPT_ECCPUBLIC_BLOB);
        if (b.BCryptImportKeyPair)(alg, null_mut(), kind, &mut handle, blob.as_ptr(), 72, 0) != 0 {
            return false;
        }
        let r = (b.BCryptVerifySignature)(handle, null(), hash.as_ptr(), 32, signature.as_ptr(), 64, 0);
        (b.BCryptDestroyKey)(handle);
        r == 0
    }
}
