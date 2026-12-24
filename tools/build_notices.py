"""
Date: 24DEC2026
Author: Jung Minkyu
Purpose: 앱에 함께 묶이는 외부 코드의 라이선스 고지(THIRD-PARTY-NOTICES.txt) 만들기

사용법: python tools/build_notices.py (외부 라이브러리나 Rust 버전을 바꾼 뒤 실행)
"""
import html
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = "x86_64-pc-windows-gnu"
# 표준 라이브러리에서 실행 파일에 들어가는 외부 코드
STD = "addr2line adler2 cfg-if compiler_builtins gimli hashbrown memchr miniz_oxide object rustc-demangle".split()


def run(*args):
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True, encoding="utf-8").stdout


def copyrights(text):
    found = re.findall(r"^\W*(Copyright (?:\(c\)|©|\d).*?)\s*$", text, re.M | re.I)
    return list(dict.fromkeys(found)) or ["(its license names no copyright holder)"]


def plain(name):
    text = (docs / "licenses" / name).read_text(encoding="utf-8")
    return text.strip()


docs = Path(run("rustc", "--print", "sysroot").strip()) / "share/doc/rust"
tree = run("cargo", "tree", "-e", "normal", "--target", TARGET, "--prefix", "none", "--format", "{p}")
used = {tuple(line.split()[:2]) for line in tree.splitlines()}
out = ["Third-party notices for PawMill", "=" * 31, "",
       "PawMill includes the code below. All of it is available under the MIT License, printed once",
       "at the end of this list, unless noted otherwise.", ""]
for p in sorted(json.loads(run("cargo", "metadata", "--format-version", "1"))["packages"], key=lambda p: p["name"]):
    if (p["name"], "v" + p["version"]) in used and p["name"] != "pawmill":
        assert "MIT" in p["license"], p["name"]
        files = [f for f in Path(p["manifest_path"]).parent.iterdir() if re.match(r"license(-mit)?(\.\w+)?$", f.name, re.I)]
        text = "\n".join(f.read_text(encoding="utf-8", errors="ignore") for f in files)
        out += [f"{p['name']} {p['version']} - {p['repository']}"] + [f"    {c}" for c in copyrights(text)]

out += ["", "Rust standard library - https://github.com/rust-lang/rust", "    Copyright (c) The Rust Project Contributors",
        "    Full list of its parts: COPYRIGHT-library.html in the Rust distribution"]
page = html.unescape(re.sub(r"<[^>]+>", "", (docs / "COPYRIGHT-library.html").read_text(encoding="utf-8")))
# 같은 이름이 여러 번 나오면 표준 라이브러리가 쓰는 마지막(가장 높은) 버전만 남긴다
blocks = {b.split()[0].rsplit("-", 1)[0]: b for b in page.split("\N{PACKAGE} ")[1:]}
for name in STD:
    if name in blocks:
        lines = [c for c in copyrights(blocks[name]) if "yyyy" not in c]
        out += [f"{blocks[name].split()[0]} (in the Rust standard library)"] + [f"    {c}" for c in lines]

# Fixed: 24DEC2026
# Purpose: mingw-w64 라이선스를 주소 대신 전문으로 넣음
# Expected Effect: The release meets the license terms of the MinGW-w64 runtime
# 원본: https://sourceforge.net/p/mingw-w64/mingw-w64/ci/master/tree/COPYING.MinGW-w64-runtime/
mingw = (ROOT / "tools/COPYING.MinGW-w64-runtime.txt").read_text(encoding="utf-8").strip()
out += ["", "-" * 70, "MIT License", "", plain("MIT.txt").split("\n\n", 2)[-1], "",
        "-" * 70, "Unicode data tables in the Rust standard library", "", plain("Unicode-3.0.txt"), "",
        "-" * 70, "MinGW-w64 runtime - https://www.mingw-w64.org", "", mingw, "",
        "-" * 70, "GCC runtime library (GPL-3.0 with the GCC Runtime Library Exception 3.1)", "",
        "Copyright (c) Free Software Foundation, Inc. - https://gcc.gnu.org", ""]
(ROOT / "THIRD-PARTY-NOTICES.txt").write_text("\n".join(out), encoding="utf-8", newline="\n")
