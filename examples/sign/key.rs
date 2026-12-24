/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 서명 키 만들기와 서명
 *
 * 개발자용 도구와 시험에서만 쓰고 배포하는 앱에는 들어가지 않는다.
 */

use std::ptr::{null, null_mut};
use windows_sys::Win32::Security::Cryptography::*;

/// (비밀 키, 공개 키)
pub fn generate() -> Option<(Vec<u8>, [u8; 64])> {
    unsafe {
        let mut key = null_mut();
        if BCryptGenerateKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, &mut key, 256, 0) != 0 {
            return None;
        }
        let mut blob = vec![0; 104];
        let mut size = 0;
        let ok = BCryptFinalizeKeyPair(key, 0) == 0
            && BCryptExportKey(key, null_mut(), BCRYPT_ECCPRIVATE_BLOB, blob.as_mut_ptr(), 104, &mut size, 0)
                == 0;
        BCryptDestroyKey(key);
        let public = public(&blob)?;
        (ok && size == 104).then_some((blob, public))
    }
}

/// 비밀 키 파일에 함께 들어 있는 공개 키
pub fn public(private: &[u8]) -> Option<[u8; 64]> {
    (private.len() == 104).then(|| private[8..72].try_into().ok())?
}

pub fn sign(private: &[u8], data: &[u8]) -> Option<Vec<u8>> {
    let hash = crate::crypto::sha256(data)?;
    let mut key = null_mut();
    let mut out = vec![0; 64];
    let mut size = 0;
    unsafe {
        let (alg, kind) = (BCRYPT_ECDSA_P256_ALG_HANDLE, BCRYPT_ECCPRIVATE_BLOB);
        let length = private.len() as u32;
        if BCryptImportKeyPair(alg, null_mut(), kind, &mut key, private.as_ptr(), length, 0) != 0 {
            return None;
        }
        let r = BCryptSignHash(key, null(), hash.as_ptr(), 32, out.as_mut_ptr(), 64, &mut size, 0);
        BCryptDestroyKey(key);
        (r == 0 && size == 64).then_some(out)
    }
}
