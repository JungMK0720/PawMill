/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 아이콘, 버전 정보, 매니페스트를 실행 파일에 넣기
 *
 * 리소스 컴파일러를 따로 설치하지 않아도 되도록 링커가 읽는 오브젝트 파일을 직접 만든다.
 */

use std::{env, fs, path::Path};

const ICON: u32 = 3;
const GROUP_ICON: u32 = 14;
const VERSION: u32 = 16;
const MANIFEST: u32 = 24;

/// 버튼과 목록을 요즘 Windows 모양으로 그리고, 모니터마다 다른 배율을 앱이 직접 처리한다.
const MANIFEST_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency><dependentAssembly>
    <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0"
      processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
  </dependentAssembly></dependency>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
    <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
  </requestedPrivileges></security></trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application>
    <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
  </application></compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings>
    <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
  </windowsSettings></application>
</assembly>"#;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=art/icon.ico");
    let target = |key: &str| env::var(format!("CARGO_CFG_TARGET_{key}")).unwrap_or_default();
    if target("OS") != "windows" || target("ARCH") != "x86_64" {
        return;
    }
    let (group, icons) = icons(&fs::read("art/icon.ico").expect("art/icon.ico"));
    let resources = [
        (ICON, icons),
        (GROUP_ICON, vec![group]),
        (VERSION, vec![version()]),
        (MANIFEST, vec![MANIFEST_XML.as_bytes().to_vec()]),
    ];
    let file = Path::new(&env::var("OUT_DIR").unwrap()).join("resources.o");
    fs::write(&file, object(&resources)).unwrap();
    println!("cargo:rustc-link-arg-bins={}", file.display());
}

fn put(out: &mut Vec<u8>, values: &[u32]) {
    values.iter().for_each(|v| out.extend(v.to_le_bytes()));
}

fn put16(out: &mut Vec<u8>, values: &[u16]) {
    values.iter().for_each(|v| out.extend(v.to_le_bytes()));
}

fn align(out: &mut Vec<u8>, n: usize) {
    out.resize(out.len().next_multiple_of(n), 0);
}

/// ico 파일을 그림 목록과 각 그림을 가리키는 목차로 나눈다.
fn icons(ico: &[u8]) -> (Vec<u8>, Vec<Vec<u8>>) {
    let count = u16::from_le_bytes([ico[4], ico[5]]);
    let (mut group, mut images) = (ico[..6].to_vec(), Vec::new());
    for (i, entry) in ico[6..].as_chunks::<16>().0.iter().take(count as usize).enumerate() {
        let number = |at: usize| u32::from_le_bytes(entry[at..at + 4].try_into().unwrap()) as usize;
        let (size, start) = (number(8), number(12));
        group.extend(&entry[..12]);
        put16(&mut group, &[i as u16 + 1]);
        images.push(ico[start..start + size].to_vec());
    }
    (group, images)
}

/*
 * Fixed: 24DEC2026
 * Purpose: 실행 파일 속성의 저작권에 제작자 이름을 넣음
 * Expected Effect: Users can see who made the app in the file properties
 */
/// 탐색기 속성과 작업 관리자에 보이는 이름과 버전
fn version() -> Vec<u8> {
    let text = env::var("CARGO_PKG_VERSION").unwrap();
    let mut n = text.split(['.', '-']).map(|p| p.parse::<u32>().unwrap_or(0));
    let mut next = || n.next().unwrap_or(0);
    let (high, low) = (next() << 16 | next(), next() << 16);
    let mut fixed = Vec::new();
    put(&mut fixed, &[0xFEEF_04BD, 0x1_0000, high, low, high, low, 0x3F, 0, 0x4_0004, 1, 0, 0, 0]);

    let string = |key: &str, value: &str| {
        let mut wide = Vec::new();
        put16(&mut wide, &value.encode_utf16().chain([0]).collect::<Vec<_>>());
        block(key, &wide, true, &[])
    };
    let strings = [
        string("FileDescription", "PawMill"),
        string("FileVersion", &text),
        string("LegalCopyright", "Copyright (c) 2026 Jung Minkyu, GPL-3.0-only"),
        string("OriginalFilename", "pawmill.exe"),
        string("ProductName", "PawMill"),
        string("ProductVersion", &text),
    ];
    let table = block("040904B0", &[], true, &strings);
    let translation = block("Translation", &[0x09, 0x04, 0xB0, 0x04], false, &[]);
    let children =
        [block("StringFileInfo", &[], true, &[table]), block("VarFileInfo", &[], true, &[translation])];
    block("VS_VERSION_INFO", &fixed, false, &children)
}

fn block(key: &str, value: &[u8], text: bool, children: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0; 6];
    put16(&mut out, &key.encode_utf16().chain([0]).collect::<Vec<_>>());
    align(&mut out, 4);
    out.extend(value);
    for child in children {
        align(&mut out, 4);
        out.extend(child);
    }
    let length = if text { value.len() / 2 } else { value.len() };
    for (i, v) in [out.len(), length, text as usize].into_iter().enumerate() {
        out[i * 2..i * 2 + 2].copy_from_slice(&(v as u16).to_le_bytes());
    }
    out
}

/// `.rsrc` 구역 하나만 든 COFF 오브젝트. 리소스는 종류 → 번호 → 언어 순서의 나무로 적는다.
fn object(types: &[(u32, Vec<Vec<u8>>)]) -> Vec<u8> {
    const DIR: usize = 16;
    const ENTRY: usize = 8;
    const LEAF: usize = 16;
    const SUBDIR: u32 = 0x8000_0000;
    let count: usize = types.iter().map(|(_, items)| items.len()).sum();
    let names_at = DIR + types.len() * ENTRY;
    let languages_at = names_at + types.len() * DIR + count * ENTRY;
    let leaves_at = languages_at + count * (DIR + ENTRY);
    let data_at = leaves_at + count * LEAF;

    let directory = |out: &mut Vec<u8>, entries: usize| {
        put(out, &[0, 0, 0]);
        put16(out, &[0, entries as u16]);
    };
    let (mut tree, mut names, mut languages) = (Vec::new(), Vec::new(), Vec::new());
    let (mut leaves, mut data, mut relocations) = (Vec::new(), Vec::new(), Vec::new());
    directory(&mut tree, types.len());
    let mut n = 0;
    for (kind, items) in types {
        put(&mut tree, &[*kind, SUBDIR | (names_at + names.len()) as u32]);
        directory(&mut names, items.len());
        for (i, item) in items.iter().enumerate() {
            put(&mut names, &[i as u32 + 1, SUBDIR | (languages_at + languages.len()) as u32]);
            directory(&mut languages, 1);
            put(&mut languages, &[0x409, (leaves_at + leaves.len()) as u32]);
            // 데이터 위치는 링커가 실제 주소로 바꾼다
            put(&mut relocations, &[(leaves_at + leaves.len()) as u32, 0]);
            put16(&mut relocations, &[3]);
            put(&mut leaves, &[(data_at + data.len()) as u32, item.len() as u32, 0, 0]);
            data.extend(item);
            align(&mut data, 8);
            n += 1;
        }
    }
    let section = [tree, names, languages, leaves, data].concat();
    let raw_at = 20 + 40;
    let relocations_at = raw_at + section.len();
    let symbols_at = relocations_at + relocations.len();

    let mut out = Vec::new();
    put16(&mut out, &[0x8664, 1]);
    put(&mut out, &[0, symbols_at as u32, 1]);
    put16(&mut out, &[0, 0]);
    out.extend(b".rsrc\0\0\0");
    put(&mut out, &[0, 0, section.len() as u32, raw_at as u32, relocations_at as u32, 0]);
    put16(&mut out, &[n, 0]);
    put(&mut out, &[0x4030_0040]);
    out.extend(section);
    out.extend(relocations);
    out.extend(b".rsrc\0\0\0");
    put(&mut out, &[0]);
    put16(&mut out, &[1, 0]);
    out.extend([3, 0]);
    put(&mut out, &[4]);
    out
}
