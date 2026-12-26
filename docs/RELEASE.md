# 배포 방법

총총은 `releases/latest/download/`에서 `update.txt`(버전, 크기, 파일이 바뀌었는지 확인하는 SHA-256 값)와 `update.sig`(그 파일의 서명)를 받습니다. 서명이 앱 안의 공개 키(`update.pub`)와 맞을 때만 `pawmill.exe`를 받습니다. `update.pub`에 키가 없으면 자동 업데이트는 꺼져 있고 네트워크에 접속하지 않습니다.

> **처음이라면** 아래 [처음 한 번만 할 일](#처음-한-번만-할-일)을 먼저 마치고 이어서 진행하세요.

## 새 버전 내기

아래 `0.2.0`과 `v0.2.0`은 예시입니다. 이번에 낼 버전 번호로 바꿔 쓰세요.

- [ ] **1. 버전 번호 올리기**\
  `Cargo.toml`의 `version`을 `0.2.0`처럼 숫자 세 개만 써서 바꿉니다. 이미 낸 번호는 다시 쓰지 마세요.
- [ ] **2. 화면 그림 확인**\
  앱 화면이 달라졌다면 `docs/images` 안의 그림을 다시 찍습니다.\
  동물이나 운동 기구 그림이 바뀌었다면 README 맨 위의 움직이는 그림(한국어는 `docs/cast.png`, 그 밖의 언어는 `docs/cast.en.png`)은 찍지 말고 `cargo run --example cast`로 다시 만듭니다.
- [ ] **3. 시험과 빌드**\
  첫 줄(`python tools/build_notices.py`)은 외부 라이브러리나 Rust 버전이 바뀌었을 때만 실행하세요.

  ```
  python tools/build_notices.py
  cargo test
  cargo build --release
  ```

- [ ] **4. 실행 파일 서명**\
  실행 파일의 버전이 다르거나 키가 `update.pub`과 맞지 않으면 멈춥니다.

  ```
  cargo run --release --example sign -- sign E:\보관할곳\pawmill.key target\release\pawmill.exe
  ```

  > **실수하기 쉬운 곳:** 서명한 뒤 다시 빌드하면 해시값이 달라집니다. 다시 빌드했다면 4번부터 다시 하세요.

- [ ] **5. 커밋과 릴리스 초안 만들기**\
  버전을 올린 `Cargo.toml`, `Cargo.lock`과 함께 바뀐 파일(라이선스 고지, 화면 그림 등)을 커밋하고, `develop`을 `main`에 병합합니다. GitHub에서 `main`을 대상으로 `v0.2.0` 태그의 릴리스 **초안**을 만들고, 아래 5개 파일을 이름 그대로 올립니다.
  - `target\release`: `pawmill.exe`, `update.txt`, `update.sig`
  - 저장소 맨 위: `LICENSE`, `THIRD-PARTY-NOTICES.txt`
- [ ] **6. 다섯 파일 확인 후 공개**\
  다섯 파일이 빠짐없이 올라갔는지 확인한 뒤 공개합니다. 첫 배포라면 [처음 한 번만 할 일](#처음-한-번만-할-일)의 README 수정도 함께 끝내세요.
- [ ] **7. Release check 통과 확인**\
  공개하면 GitHub의 "Release check"가 올라간 파일을 다시 받아 버전, 크기, 해시, 서명을 자동으로 검사합니다. 저장소의 Actions 탭에서 초록색 표시가 뜨는지 보세요. 실패하면 올린 파일이 잘못된 것이므로 바로 점검하세요. 키를 바꾸는 버전(`--change-key`)은 옛 키로 서명하므로 이때만 서명 검사에서 실패하는 것이 정상입니다. 비밀 키는 GitHub에 올리지 않고 서명은 항상 내 PC에서 합니다.

> **주의:** 미리 보기(pre-release)로 공개하면 자동 업데이트되지 않습니다.

> **되돌릴 수 없는 사항:** 문제가 있는 버전을 이미 냈다면 고쳐서 더 높은 번호로 다시 내세요. 앱은 낮은 버전으로 돌아가지 않습니다. 시작하지 못하는 버전은 각 PC에서 이전 버전으로 되돌아가고 다시 받지 않습니다.

## Microsoft Store에 내기

1. 버전을 올린 PR에서 `Store package` 검사가 끝나기를 기다리세요. 이 검사가 MSIX를 만들고 설치해 확인합니다.
2. 검사를 통과하면 그 페이지의 Artifacts에서 `store-package`를 내려받아 압축을 푸세요. 보관 기간은 30일입니다.
3. [Partner Center](https://aka.ms/submitwindowsapp)에서 앱을 열어 새 제출을 만들고, Packages에 `.msix` 파일을 올리세요. 서명은 스토어가 처리합니다.
4. `runFullTrust`를 쓰는 이유를 물으면 일반 Windows 데스크톱 앱이라 필요하다고 적으세요.
5. 첫 제출은 Visibility를 Private audience로 골라 본인 계정에서만 먼저 받아 보세요. 한 번 Public으로 내면 Private로 바꿀 수 없습니다.
6. 심사는 최대 3영업일 걸립니다. 통과하면 스토어에서 설치해 자동 시작과 기록을 확인한 뒤, 새 제출에서 Public으로 바꾸세요.

- `store/AppxManifest.xml`의 Identity 값은 스토어가 정한 값이므로 바꾸지 마세요.
- PC에 Windows SDK가 있으면 `pwsh store/build.ps1`로 MSIX를 직접 만들 수도 있습니다.

## 처음 한 번만 할 일

### 서명 키 만들기

1. 저장소 바깥에 비밀 키를 만듭니다. 이미 있는 파일은 덮어쓰지 않으며, 저장소 안에는 만들 수 없습니다.

   ```
   cargo run --release --example sign -- key E:\보관할곳\pawmill.key
   ```

2. 공개 키가 `update.pub`에 자동으로 들어갑니다. 이 파일을 커밋하세요. 이때부터 빌드한 앱이 자동으로 업데이트됩니다.

> **보안 주의:** 비밀 키는 지정한 파일에만 저장되며 암호로 잠겨 있지 않습니다. 다른 사람이 읽을 수 없는 곳에 두고, 다른 저장 장치에도 하나 더 보관하세요.

### 첫 배포 안내 고치기

- [README.md](../README.md)와 [README.en.md](../README.en.md)의 "내려받기" 부분을 `https://github.com/JungMK0720/PawMill/releases/latest`로 바꿉니다.
- GitHub에서 받은 파일은 Windows용 코드 서명이 없어서 처음 실행할 때 Windows가 경고를 보일 수 있다는 안내도 함께 적습니다.

## 비밀 키를 잃었을 때

> **되돌릴 수 없는 사항:** 이미 설치된 앱에는 더 이상 자동 업데이트를 보낼 수 없습니다.

- [ ] `update.pub`에서 키 줄을 지웁니다.
- [ ] 위 "서명 키 만들기"의 명령으로 새 키를 만들고, 새 버전을 빌드해 냅니다.
- [ ] 릴리스 설명과 README에 직접 내려받아 달라고 안내합니다.

새 버전부터는 다시 자동으로 업데이트됩니다.

## 비밀 키가 유출됐을 때

유출된 키만으로는 가짜 업데이트를 보낼 수 없고 GitHub 릴리스까지 바꿀 수 있어야 합니다. 그래도 바로 바꾸세요.

- [ ] **1. 계정 보호와 파일 확인**\
  GitHub 계정의 비밀번호와 토큰을 바꾸고, 기존 릴리스 파일이 바뀌지 않았는지 확인합니다.
- [ ] **2. 새 키 만들기**\
  `update.pub`에서 키 줄을 지우고 위 "서명 키 만들기"의 명령으로 새 키를 만듭니다. 이미 있는 파일은 덮어쓰지 않으니 옛 키와 다른 파일 이름을 쓰세요.
- [ ] **3. 전환 버전 내기**\
  버전을 올려 빌드하고, **이번 한 번만 옛 키**로 서명해 냅니다. 설치된 앱은 옛 키만 알고 있기 때문입니다.

  ```
  cargo run --release --example sign -- sign E:\보관할곳\옛키.key target\release\pawmill.exe --change-key
  ```

- [ ] **4. 다음 버전부터 새 키로 서명**\
  그다음 버전부터 새 키로 서명합니다. 3번 버전을 건너뛴 PC는 자동으로 업데이트되지 않으므로, 충분히 기다린 뒤 다음 버전을 내고 직접 내려받는 방법도 안내하세요.

## 이 PC에서 업데이트 시험하기

`--features update-test`로 빌드하면 이 PC에서 업데이트 동작을 시험할 수 있습니다.

- `PAWMILL_TEST_PORT`의 로컬 서버와 `PAWMILL_TEST_KEY`의 공개 키를 씁니다.
- `--data`로 실행해도 시작 15초 뒤에 업데이트를 확인합니다.
- 이 기능은 배포 빌드에 들어가지 않으며, 이렇게 빌드한 파일은 서명 도구와 설치된 앱이 모두 거부합니다.
