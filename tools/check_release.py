"""
/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 릴리스에 올릴(올린) 다섯 파일의 버전, 크기, 해시, 서명 확인
 */

python tools/check_release.py <파일 폴더> <태그>

openssl 명령이 필요하다. 키를 바꾸는 버전(--change-key)은 옛 키로 서명하므로 서명 확인에서 멈추는 것이 정상이다.
"""

import hashlib
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILES = {"pawmill.exe", "update.txt", "update.sig", "LICENSE", "THIRD-PARTY-NOTICES.txt"}
# P-256 공개 키를 openssl이 읽는 형식(DER)으로 바꿀 때 앞에 붙는 값
SPKI = bytes.fromhex("3059301306072a8648ce3d020106082a8648ce3d030107034200" "04")


def check(ok, text):
    print("통과" if ok else "실패", text)
    if not ok:
        sys.exit(1)


def der(signature):
    """r과 s를 이어 붙인 서명을 DER로"""
    out = b""
    for n in (signature[:32], signature[32:]):
        n = n.lstrip(b"\0") or b"\0"
        n = b"\0" + n if n[0] & 0x80 else n
        out += bytes([2, len(n)]) + n
    return bytes([0x30, len(out)]) + out


def signed(key, data, signature):
    with tempfile.TemporaryDirectory() as d:
        d = Path(d)
        (d / "key").write_bytes(SPKI + key)
        (d / "sig").write_bytes(der(signature))
        (d / "data").write_bytes(data)
        command = ["openssl", "dgst", "-sha256", "-keyform", "DER", "-verify", d / "key"]
        run = subprocess.run([*command, "-signature", d / "sig", d / "data"], capture_output=True)
        return run.returncode == 0


def main():
    folder, tag = Path(sys.argv[1]), sys.argv[2]
    names = {p.name for p in folder.iterdir()}
    check(names == FILES, f"파일 다섯 개: {', '.join(sorted(names))}")

    data = (folder / "update.txt").read_bytes()
    info = dict(line.split(" = ", 1) for line in data.decode().splitlines())
    exe = (folder / "pawmill.exe").read_bytes()
    check(tag == "v" + info["version"], f"태그 {tag}, 버전 {info['version']}")
    # 탐색기 속성에 보이는 버전
    label = "FileVersion\0".encode("utf-16-le")
    at = exe.index(label) + len(label)
    version = exe[at : at + 40].decode("utf-16-le", "ignore").lstrip("\0").split("\0")[0]
    check(version == info["version"], f"실행 파일 버전 {version}")
    check(len(exe) == int(info["size"]), f"크기 {len(exe)}")
    check(hashlib.sha256(exe).hexdigest() == info["sha256"], f"해시 {info['sha256']}")

    lines = (ROOT / "update.pub").read_text("utf-8").splitlines()
    key = bytes.fromhex(next(x for x in lines if x and not x.startswith("#")))
    signature = (folder / "update.sig").read_bytes()
    check(len(signature) == 64 and signed(key, data, signature), "서명이 update.pub과 맞음")
    for name in ("LICENSE", "THIRD-PARTY-NOTICES.txt"):
        same = (folder / name).read_text("utf-8") == (ROOT / name).read_text("utf-8")
        check(same, f"{name}이 저장소와 같음")


if __name__ == "__main__":
    main()
