# 배포 방법

앱은 `releases/latest/download/`에서 `update.txt`(버전, 크기, SHA-256)와 `update.sig`(그 파일의 서명)를 받고, 서명이 앱 안의 공개 키(`update.pub`)와 맞을 때만 `pawmill.exe`를 받습니다. `update.pub`에 키가 없으면 자동 업데이트는 꺼져 있고 네트워크에 접속하지 않습니다.

## 처음 한 번: 키 만들기

```
cargo run --release --example sign -- key E:\보관할곳\pawmill.key
```

- 비밀 키는 지정한 파일에만 저장됩니다. 저장소 안에는 만들 수 없고, 이미 있는 파일은 덮어쓰지 않습니다.
- 비밀 키 파일은 암호로 잠겨 있지 않습니다. 다른 사람이 읽을 수 없는 곳에 두고, 다른 저장 장치에도 하나 더 보관하세요.
- 공개 키는 `update.pub`에 자동으로 적힙니다. 이 파일을 커밋하세요. 이때부터 빌드한 앱이 자동으로 업데이트됩니다.

## 새 버전 내기

1. `Cargo.toml`의 `version`을 올립니다. `0.2.0`처럼 숫자 세 개만 쓰고, 이미 낸 번호는 다시 쓰지 않습니다.
2. 시험하고 빌드합니다. 외부 라이브러리나 Rust 버전이 바뀌었으면 라이선스 고지도 다시 만듭니다.
   ```
   python tools/build_notices.py
   cargo test
   cargo build --release
   ```
3. 서명합니다. 실행 파일의 버전이 다르거나 키가 `update.pub`과 맞지 않으면 멈춥니다.
   ```
   cargo run --release --example sign -- sign E:\보관할곳\pawmill.key target\release\pawmill.exe
   ```
4. 버전을 커밋하고, GitHub에서 `v0.2.0` 태그로 릴리스 **초안**을 만들어 `target\release`의 `pawmill.exe`, `update.txt`, `update.sig`를 이름 그대로 올립니다. 저장소의 `LICENSE`와 `THIRD-PARTY-NOTICES.txt`도 함께 올립니다.
5. 다섯 파일이 다 있는지 보고 공개합니다. 미리 보기(pre-release)는 자동 업데이트되지 않습니다.

서명한 뒤 다시 빌드하면 해시가 달라지므로 3번부터 다시 합니다.

문제가 있는 버전을 냈다면 고쳐서 더 높은 번호로 냅니다. 앱은 낮은 버전으로 돌아가지 않습니다. 시작하지 못하는 버전은 각 PC에서 이전 버전으로 되돌아가고 다시 받지 않습니다.

## 비밀 키를 잃었을 때

이미 설치된 앱에는 더 이상 자동 업데이트를 보낼 수 없습니다. `update.pub`에서 키 줄을 지우고 새 키를 만들어 새 버전을 낸 다음, 릴리스 설명과 README에 직접 내려받아 달라고 안내합니다. 새 버전부터는 다시 자동으로 업데이트됩니다.

## 비밀 키가 유출됐을 때

유출된 키만으로는 부족하고 GitHub 릴리스까지 바꿀 수 있어야 가짜 업데이트를 보낼 수 있습니다. 그래도 바로 바꿉니다.

1. GitHub 계정의 비밀번호와 토큰을 바꾸고, 릴리스 파일이 바뀌지 않았는지 확인합니다.
2. `update.pub`에서 키 줄을 지우고 새 키를 만듭니다.
3. 버전을 올려 빌드하고, 이번 한 번만 **옛 키**로 서명해 냅니다. 설치된 앱은 옛 키만 알고 있기 때문입니다.
   ```
   cargo run --release --example sign -- sign E:\보관할곳\옛키.key target\release\pawmill.exe --change-key
   ```
4. 그다음 버전부터 새 키로 서명합니다. 3번 버전을 건너뛴 PC는 자동으로 업데이트되지 않으므로, 충분히 기다린 뒤 다음 버전을 내고 직접 내려받는 방법도 안내합니다.

## 업데이트를 이 PC에서 시험하기

`--features update-test`로 빌드하면 `PAWMILL_TEST_PORT`의 로컬 서버와 `PAWMILL_TEST_KEY`의 공개 키를 쓰고, `--data`로 실행해도 시작 15초 뒤에 확인합니다. 이 기능은 배포 빌드에 들어가지 않으며, 이렇게 빌드한 파일은 서명 도구와 설치된 앱이 모두 거부합니다.
