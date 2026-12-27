# 참여하기

[English](#contributing-to-pawmill)

총총(PawMill)은 하루에 PC로 몇 시간 작업했는지 자동으로 재는 무료 오픈소스 Windows 앱입니다. 일하는 동안 러닝머신 위에서 픽셀아트 동물이 달리고, 작업시간이 쌓이면 도감에 새 동물이 열립니다.

오픈소스에 처음 참여하시는 분도 환영합니다. 아래 규칙을 가볍게 훑어보고 시작하시면 서로 시간을 아낄 수 있습니다.

## 어디에 남기면 되나요?

| 하려는 일 | 남기는 곳 |
| --- | --- |
| 버그 알리기, 기능 제안 | [이슈 페이지](https://github.com/JungMK0720/PawMill/issues/new/choose)에서 알맞은 양식을 고르세요. |
| 캐릭터 보태기 | [docs/CHARACTERS.md](docs/CHARACTERS.md)를 보고 PR(고친 내용을 합쳐 달라는 요청)을 보내세요. 코드가 어렵다면 위 이슈 페이지에서 `캐릭터 보내기` 양식에 그림만 올리셔도 됩니다. |
| 스킨 보태기 | [docs/SKINS.md](docs/SKINS.md)를 보고 PR을 보내세요. 코드가 어렵다면 위 이슈 페이지에서 `스킨 보내기` 양식에 색을 적은 `skin.txt` 내용만 올리셔도 됩니다. |
| 오타, 번역, 작은 버그 고치기 | 이슈를 열지 않고 바로 PR을 보내세요. |
| 새 기능, 화면 변경, 새 라이브러리 | 먼저 이슈에서 이야기를 나눈 뒤 PR을 보내세요. |
| 보안 문제 | 공개 이슈에는 적지 말고 [비공개 신고 양식](https://github.com/JungMK0720/PawMill/security/advisories/new)으로 보내 주세요. 저장소 주인만 볼 수 있습니다. |

한 사람이 관리하는 프로젝트라 답이 며칠 늦을 수 있습니다.

## 처음이라면 이렇게 시작하세요

아래에서 맞는 방법을 골라 시작하세요. 코드가 필요 없는 일과 코드로 참여하는 순서를 차례로 안내합니다.

### 코드 없이 도울 수 있는 일

- **번역**: 일본어나 중국어(간체)에서 어색한 문구는 [이슈 #66](https://github.com/JungMK0720/PawMill/issues/66)에 알려 주세요.
- **Windows 10**: 앱을 켜 보고 결과를 [이슈 #45](https://github.com/JungMK0720/PawMill/issues/45)에 남겨 주세요.
- **그림이나 스킨**: 위 표에 있는 양식으로 보내 주세요.
- **도움을 기다리는 일**: [help wanted 목록](https://github.com/JungMK0720/PawMill/labels/help%20wanted)에 모아 두었습니다.

맡고 싶은 이슈가 있으면 하겠다고 댓글을 남겨 주세요. 다른 사람과 일이 겹치지 않습니다.

### 코드로 참여하는 순서

1. Windows에 Git과 [Rust](https://rustup.rs)를 설치하세요. 다른 컴파일러는 필요 없습니다. Rust는 아래 3번의 버전을 쓰면 됩니다.
2. GitHub에서 저장소를 포크(내 계정으로 복사)하세요. 이때 `Copy the main branch only` 체크를 꺼야 `develop`도 함께 복사됩니다. 이어서 컴퓨터로 내려받고, `develop`에서 따로 작업할 브랜치를 만드세요.
   ```
   git clone https://github.com/내-아이디/PawMill.git
   cd PawMill
   git switch develop
   git switch -c fix/my-change
   ```
3. 자동 검사에서 쓰는 것과 같은 버전의 Rust 도구를 설치하고, 이 폴더에서 쓰도록 지정하세요.
   ```
   rustup toolchain install 1.100.1-x86_64-pc-windows-gnu --profile minimal --component rustfmt,clippy
   rustup override set 1.100.1-x86_64-pc-windows-gnu
   ```
4. 시험용 폴더를 따로 지정해 실행하세요. 평소 작업 기록과 섞이지 않습니다.
   ```
   cargo run -- --data test-data
   ```
   `test-data` 폴더는 커밋(변경 내용 기록)하지 마세요.
5. 수정이 끝나면 아래 "PR 규칙"의 세 명령을 실행하세요. 그다음 변경 내용을 커밋해 내 포크에 올리고 `develop`으로 PR을 보내세요.
   ```
   git push -u origin fix/my-change
   ```

진행하다 막히면 다 끝내지 못했더라도 초안 PR(`Draft`)이나 이슈로 물어봐도 됩니다.

## 받지 않는 것

메모리를 적게 쓰고 개인정보를 모으지 않는 것이 총총의 가장 중요한 원칙입니다. 그래서 잘 만든 코드나 기능이라도 아래 내용은 받지 않습니다.

- 계정, 서버, 순위표, 사용 통계를 모으는 기능
- 누른 키, 쓴 앱의 이름, 창 제목, 화면을 저장하거나 보내는 기능
- 작업시간을 늘리는 기능, 생산성을 평가하는 기능
- 남의 그림이나 다른 작품의 캐릭터

## PR 규칙

1. 저장소를 포크(내 계정으로 복사)한 뒤 `develop`에서 따로 작업할 브랜치를 만드세요. PR도 `develop`으로 보내 주세요. `main`에는 배포할 버전만 담습니다.
2. PR 하나에 한 가지 변경만 담으세요.
3. PR을 보내면 GitHub가 아래 세 명령과 배포 빌드를 자동으로 검사합니다. 처음 참여하는 분의 PR은 저장소 주인이 검사 시작을 눌러야 실행됩니다. 미리 직접 실행해 보면 문제를 빨리 고칠 수 있습니다.
   ```
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
4. 앱을 직접 실행해 확인하세요. 화면이 달라졌다면 바꾸기 전과 후의 그림을 PR에 붙여 주세요.
5. AI 등 도구를 써서 만든 코드도 괜찮지만, 내용을 이해하고 직접 확인한 것만 보내세요. 도구가 커밋(변경 기록)에 붙인 서명이나 공동 작성자 줄은 빼 주세요.
6. 검토와 병합은 저장소 주인이 합니다. 수정을 부탁할 수 있고, 방향이 맞지 않으면 이유를 적고 닫을 수 있습니다.

## 코드 규칙

- **가볍게 만들기**: 새 라이브러리(미리 만들어 둔 코드 묶음)는 되도록 더하지 마세요. 꼭 필요하다면 이유와 메모리 변화를 PR에 적어 주세요. 창은 열 때 만들고, 닫으면 쓰던 것을 모두 해제(정리)합니다.
- **네 언어로 쓰기**: 앱은 네 언어(한국어, 영어, 일본어, 중국어 간체)를 지원합니다. 코드에는 화면에 나오는 글을 `tr!("한국어", "English")`처럼 두 언어로 적으세요. 일본어와 중국어는 `src/lang/ja.rs`와 `src/lang/zh.rs`의 표에 `("English", "번역")`을 한 줄씩 더합니다. 빠진 번역은 `cargo test`가 어느 줄의 글인지 알려 줍니다. 모르는 언어는 비워 두고 PR에 적어 주시면 함께 채웁니다. 일본어와 중국어는 원어민이 아직 확인하지 않은 시험 번역이라, 어색한 표현을 고치는 PR을 환영합니다.
- **잠긴 것까지 시험하기**: `pawmill.exe --data 폴더`로 실행하면 평소 기록과 따로 시험할 수 있습니다. 그 폴더의 `config.txt`에 `unlock_all = on`을 한 줄 적으면 시간을 채우지 않고도 모든 동물, 운동, 스킨을 골라 볼 수 있습니다. 그 줄을 지우면 원래대로 돌아옵니다.
- **테스트 함께 고치기**: 시간 계산이나 기록 파일을 다루는 코드를 바꾸면 테스트도 함께 고치세요.
- **개발 환경**: 배포 파일은 Rust 1.100(`x86_64-pc-windows-gnu`)으로 만듭니다. Windows에서 Rust를 설치할 때 기본으로 쓰이는 MSVC 도구로도 빌드, 테스트, 코드 점검(clippy)이 통과하며, PR마다 자동으로 검사합니다. 개발할 때는 두 환경 중 편한 쪽을 쓰시면 됩니다.
- **주석 달기**: 새 파일은 맨 위에 첫 번째 블록을, 고친 함수는 바로 위에 두 번째 블록을 다세요. `Author`에는 자기 이름이나 GitHub 아이디를 적습니다. 날짜는 `24DEC2026`처럼 일, 영문 월, 연도 순서입니다. `Purpose`는 한국어로, `Expected Effect`(기대 효과)는 영어로 써 주세요.

```rust
/*
 * Date: 24DEC2026
 * Author: 이름
 * Purpose: 이 파일을 만든 목적
 */

/*
 * Fixed: 24DEC2026
 * Purpose: 고친 목적
 * Expected Effect: What gets better (in English)
 */
```

## 기여는 자원봉사로 받습니다

총총은 많은 사람이 무료로 편하게 쓰는 타이머가 되길 바라며 만든 오픈소스 프로젝트여서, 코드, 그림, 스킨, 번역 등 모든 기여를 자원봉사로만 받고 비용은 드리지 않습니다. 원하는 것이 있다면 아래 라이선스 안에서 자유롭게 고치고 새로 만드셔도 됩니다. 비용을 받고 하고 싶은 일은 이 저장소와 별개로 본인 프로젝트에서 하시면 되며, 배포할 때 코드는 GPL-3.0에 따라 소스를 공개하고 기본 그림은 CC BY 4.0에 따라 출처를 표시해 주세요.

## 라이선스

PR을 보내면 아래 조건에 동의하는 것으로 봅니다. 권리는 만든 사람에게 그대로 있습니다.

- 코드와 문서는 GPL-3.0([LICENSE](LICENSE))으로 공개합니다.
- 캐릭터 그림과 스킨 그림은 CC BY 4.0(판매 허용)과 CC BY-NC 4.0(판매 금지) 중 만든 사람이 고른 것으로 공개합니다. 스킨의 색은 코드와 같은 GPL-3.0입니다. 생성형 AI를 썼다면 그 사실을 적어 주세요.
- 직접 만들었거나 위 라이선스로 공개할 권리가 있는 것만 보내세요.

## 함께 지킬 것

서로 존중하며 이야기해 주세요. 인신공격, 차별, 광고는 지웁니다. 같은 일이 반복되면 참여를 막을 수 있습니다. 자세한 내용은 [행동 규범](CODE_OF_CONDUCT.md)에 있습니다.

---

# Contributing to PawMill

[한국어](#참여하기)

PawMill (Korean name: 총총) is a free, open-source Windows app that automatically tracks how many hours you work on your PC each day. While you work, a pixel-art animal runs on a treadmill, and new animals unlock in your collection as your hours add up.

First-time contributors are welcome. Skim the short rules below before you start so we can save each other time.

## Where to start

| What you want to do | Where to go |
| --- | --- |
| Report a bug or suggest an idea | Go to [the issue page](https://github.com/JungMK0720/PawMill/issues/new/choose) and pick a form. |
| Add a character | Follow [docs/CHARACTERS.md](docs/CHARACTERS.md#adding-a-character) and open a pull request (PR). If you don't code, upload just your image with the `Share a character` form on the issue page above. |
| Add a skin | Follow [docs/SKINS.md](docs/SKINS.md#making-a-skin) and open a PR. If you don't code, submit just the contents of your `skin.txt` (the colors) with the `Share a skin` form on the issue page above. |
| Fix typos, translations, or small bugs | Open a PR directly. No issue needed. |
| Add a feature, change the UI, or add a library | Open an issue to talk it over before you open a PR. |
| Report a security issue | Do not post details in a public issue. Use the [private report form](https://github.com/JungMK0720/PawMill/security/advisories/new) instead. Only the repository owner can see your report. |

One person maintains PawMill, so replies may take a few days.

## Your first contribution

Pick the path that fits you below. Non-code tasks come first, followed by the steps for code changes.

### Ways to help without code

- **Translations**: If you spot awkward Japanese or Simplified Chinese wording, let us know in [issue #66](https://github.com/JungMK0720/PawMill/issues/66).
- **Windows 10**: Run the app and share the results in [issue #45](https://github.com/JungMK0720/PawMill/issues/45).
- **Artwork and skins**: Send them using the form in the table above.
- **Tasks waiting for help**: Browse the [help wanted list](https://github.com/JungMK0720/PawMill/labels/help%20wanted).

If you want to take an issue, leave a comment saying so to avoid duplicate work.

### Steps for code changes

1. Install Git and [Rust](https://rustup.rs) on Windows. No other compiler is needed. Use the version listed in step 3.
2. Fork this repository on GitHub. Uncheck `Copy the main branch only` so that `develop` is copied too. Then clone your fork and create a branch from `develop`.
   ```
   git clone https://github.com/YOUR-NAME/PawMill.git
   cd PawMill
   git switch develop
   git switch -c fix/my-change
   ```
3. Install the same Rust version and tools that automated checks use, then set them for this folder.
   ```
   rustup toolchain install 1.100.1-x86_64-pc-windows-gnu --profile minimal --component rustfmt,clippy
   rustup override set 1.100.1-x86_64-pc-windows-gnu
   ```
4. Run the app with a test folder so it does not mix with your regular data.
   ```
   cargo run -- --data test-data
   ```
   Do not commit the `test-data` folder.
5. When your changes are ready, run the three commands in the "Pull request rules" section below. Then commit your changes, push them to your fork, and open a PR targeting `develop`.
   ```
   git push -u origin fix/my-change
   ```

If you get stuck, open a draft PR (`Draft`) or an issue to ask for help, even if your work is not finished.

## What we don't accept

Keeping memory usage low and collecting no personal data are our top priorities. Even if a change is well made, we don't accept:

- Accounts, servers, leaderboards, or usage analytics
- Saving or sending keystrokes, app names, window titles, or screenshots
- Features that inflate work hours or score your productivity
- Someone else's art or characters from other works

## Pull request rules

1. Fork the repository, create a new branch from `develop`, and open your PR against `develop`. Only release versions live on `main`.
2. Keep each PR to one change.
3. When you submit a PR, GitHub automatically runs the three commands below and the release build. For a first-time contributor's PR, the repository owner must start the checks. Run the commands yourself first to fix issues faster:
   ```
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
4. Run the app yourself to make sure it works. If the UI changed, attach before and after screenshots to the PR.
5. Code written with AI or other tools is fine, as long as you understand it and checked it yourself. Remove any tool signatures or co-author lines from your commits.
6. The maintainer reviews and merges PRs, and may ask for changes or close a PR with a reason if it doesn't fit the project.

## Code guidelines

- **Stay lightweight**: Avoid adding new libraries whenever possible. If you need one, explain why and note the memory impact in your PR. Create a window only when it's opened, and free everything it uses when it's closed.
- **Write in four languages**: The app supports four languages: Korean, English, Japanese, and Simplified Chinese. Wrap UI text in code with `tr!("한국어", "English")`, and add a `("English", "translation")` line to the tables in `src/lang/ja.rs` and `src/lang/zh.rs` for Japanese and Chinese. If a translation is missing, `cargo test` tells you which line the text is on. If you don't know a language, leave it blank and note it in your PR so we can fill it in together. Japanese and Chinese are still trial translations not yet checked by native speakers, so PRs that fix awkward wording are welcome.
- **Test locked items**: Run `pawmill.exe --data folder` to test separately from your usual records. Add a line with `unlock_all = on` to `config.txt` in that folder to choose and try any animal, workout, or skin without logging the required time. Remove that line to go back to normal.
- **Update tests**: If you change time calculations or record files, update the matching tests too.
- **Toolchain**: Release files are built with Rust 1.100 (`x86_64-pc-windows-gnu`). Builds, tests, and clippy also pass with the MSVC toolchain, the default when installing Rust on Windows, and these checks run automatically on every PR. You can develop with either toolchain.
- **Comment blocks**: Put the first block at the top of a new file and the second block right above any function you change. Write your name or GitHub handle in `Author`, and format dates in day, English month, year order like `24DEC2026`. Writing every field in English is fine.

```rust
/*
 * Date: 24DEC2026
 * Author: your name or GitHub handle
 * Purpose: Why you created this file
 */

/*
 * Fixed: 24DEC2026
 * Purpose: Why you changed this function
 * Expected Effect: What gets better
 */
```

## Contributions are volunteer-only

PawMill is an open-source project built to be a free, easy-to-use timer for everyone, so all contributions (code, art, skins, translations, and more) are volunteer-only and unpaid. If you want to change something or build something new, you are free to do so under the licenses below. If you want to do paid work, please keep it separate as your own project and follow the license terms: when you distribute it, share the source for any code (GPL-3.0) and give credit for the default artwork (CC BY 4.0).

## License

By opening a PR, you agree to the terms below. You keep your copyright.

- Code and documentation are released under GPL-3.0 ([LICENSE](LICENSE)).
- Character art and skin art are released under your choice of CC BY 4.0 (commercial use allowed) or CC BY-NC 4.0 (non-commercial only). Skin colors use GPL-3.0, the same license as the code. If you used generative AI, say so.
- Only submit work you created yourself or have the right to release under these terms.

## How we treat each other

Treat each other with respect. We remove personal attacks, discrimination, and ads, and repeat behavior may lead to a block. See the [code of conduct](CODE_OF_CONDUCT.md#code-of-conduct) for details.
