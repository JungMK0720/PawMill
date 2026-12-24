# 캐릭터 만들기

[English](#adding-a-character)

총총의 러닝머신 위를 달릴 새 동물을 만들어 보세요. 코드를 몰라도 그림 파일만 있으면 보낼 수 있습니다.

![총총 강아지 캐릭터 그림 8칸을 가로로 이어 붙인 파일. 왼쪽부터 달리기 4장, 걷기 2장, 앉기 1장, 잠자기 1장](../art/characters/dog/sprites.png)

위 강아지 그림이 예시입니다. 아래 규격에 맞춰 같은 배치로 그리면 됩니다.

## 그림 규격

동작 8장을 한 파일에 가로로 이어 붙입니다.

| 항목 | 기준 |
| --- | --- |
| 파일 | `sprites.png`, RGBA PNG |
| 전체 크기 | 가로 1024 × 세로 128픽셀 |
| 칸 크기와 순서 | 128×128픽셀 8칸. 왼쪽부터 달리기 4장, 걷기 2장, 앉기 1장, 잠자기 1장 |
| 방향 | 8장 모두 오른쪽을 바라봄 |
| 배경 | 투명 배경. 반투명 픽셀 없이 투명도 값은 0 또는 255만 사용 |
| 색 수 | 32색 이하 |
| 발 위치 | 발바닥이 위에서 120번째 줄에 닿게 배치하고, 맨 아래 8줄은 비움 |
| 좌우 여백 | 양쪽을 8픽셀 이상 비움 (러닝머신 손잡이와 겹치지 않도록) |

## 잘 그리는 요령

- 달리기 4장은 0.125초마다 넘어가며 반복됩니다. 네 발이 모두 뜬 장면을 한 장 넣으면 달리는 느낌이 잘 삽니다.
- 트레이 아이콘(작업 표시줄의 작은 그림)은 앉은 그림의 오른쪽 위 64×64픽셀을 잘라 만듭니다. 얼굴이 그 안에 들어오게 그려 주세요.
- 그림을 흰 배경과 검은 배경에 모두 올려 보고, 테두리에 배경색이 남지 않았는지 확인하세요.

## 미리 보기

그림 파일을 `pawmill.exe`에 끌어다 놓으면 러닝머신 위에서 네 동작을 차례로 볼 수 있습니다. 이때 작업시간은 기록되지 않습니다.

앱이 아직 첫 배포 전이라 지금은 앱을 직접 빌드해야 합니다. 방법은 [README의 직접 빌드하기](../README.md#직접-빌드하기)에 있습니다.

## 보내기 전에 함께 적을 것

그림만 보낼 때와 코드에 직접 넣어 보낼 때 모두 아래 내용을 적어 주세요.

- 라이선스: CC BY 4.0(판매 허용)과 CC BY-NC 4.0(판매 금지) 중 하나를 고릅니다.
- 제작 방법: 직접 그렸는지, 생성형 AI를 썼는지 적습니다.
- 직접 만든 그림: 본인 작품이라는 확인이 필요합니다. 다른 작품의 캐릭터나 남의 그림은 받지 않습니다.

그림의 권리는 만든 사람에게 있고, 도감에 제작자 이름이 표시됩니다.

## 보내는 방법

### 그림만 보내기

코드를 몰라도 됩니다. [이슈 만들기 페이지](https://github.com/JungMK0720/PawMill/issues/new/choose)에서 `캐릭터 보내기`(영어 이름 `Share a character`)를 골라 그림 파일과 위 내용을 올려 주세요.

### 코드에 직접 넣어 보내기

직접 코드에 넣고 PR(고친 내용을 합쳐 달라는 요청)로 보낼 때는 아래 순서대로 하세요.

1. 그림을 `art/characters/이름표/sprites.png`에 둡니다. 이름표는 `fox`처럼 영어 소문자로 씁니다.
2. `src/friends.rs`의 `FRIENDS`에 한 줄을 더합니다. 값은 이름표, 한국어 이름, 영어 이름, 여는 데 필요한 누적 작업시간(시간 단위), 제작자 이름 순서입니다. 오래 일해야 열리는 캐릭터일수록 아래쪽에 둡니다.

   ```rust
   friend!("fox", "여우", "Fox", 500, "제작자 이름"),
   ```

3. `cargo test`를 실행합니다. 규격에 맞지 않으면 어느 칸이 왜 틀렸는지 알려 줍니다.
4. 통과하면 위 내용을 적어 PR을 보냅니다. PR 규칙은 [CONTRIBUTING.md](../CONTRIBUTING.md)에 있습니다.

---

# Adding a character

[한국어](#캐릭터-만들기)

Draw a new animal to run on the treadmill in PawMill. You do not need to write any code to submit your art.

![Eight-frame dog sprite sheet in a horizontal strip: four running frames, two walking frames, one sitting frame, and one sleeping frame](../art/characters/dog/sprites.png)

The dog sheet above is an example included with PawMill. Follow the specs below to lay out your own character the same way.

## Sprite sheet specs

Place eight frames side by side in one horizontal image.

| Item | Requirement |
| --- | --- |
| File | `sprites.png`, RGBA PNG |
| Full size | 1024 × 128 px |
| Frames | Eight 128×128 px frames from left to right: 4 running, 2 walking, 1 sitting, 1 sleeping |
| Direction | All eight frames face right |
| Background | Transparent only, with alpha values of 0 or 255 (no semi-transparent pixels) |
| Colors | 32 colors or fewer |
| Foot line | Feet touch the 120th pixel row from the top, leaving the bottom 8 rows empty |
| Side padding | Leave at least 8 px empty on both sides so the sprite clears the treadmill handles |

## Drawing tips

- The four running frames play in a loop, and each one shows for 0.125 seconds. One frame with all four feet off the ground makes the run feel lively.
- The tray icon (the small icon in the taskbar) crops the top-right 64×64 px of the sitting frame. Keep the face inside that area.
- Check your image on both white and black backgrounds to confirm no background color lingers around the edges.

## Previewing your art

Drag your image file onto `pawmill.exe` to watch all four animations play on the treadmill in order. Preview mode does not record any work time.

PawMill has not had its first release yet, so you need to build the app from source to preview. See [Build from source](../README.en.md#build-from-source) in the README for steps.

## What to include

Include these details whether you send only the image or submit it in code:

- License: choose CC BY 4.0 (commercial use allowed) or CC BY-NC 4.0 (non-commercial only).
- How it was made: state whether you drew it by hand or used generative AI.
- Original work: confirm you made it yourself. Characters from other works and art made by others are not accepted.

You keep the rights to your art, and your name is shown in the collection.

## How to submit

### Send the image only

No coding is needed. Open the [new issue page](https://github.com/JungMK0720/PawMill/issues/new/choose), choose `Share a character` (`캐릭터 보내기` in Korean), and attach your image with the details above.

### Add it in code

To add the character yourself and open a pull request (PR), follow these steps:

1. Save your image to `art/characters/<id>/sprites.png`. Use lowercase English letters for `<id>`, such as `fox`.
2. Add one line to `FRIENDS` in `src/friends.rs`. The fields are `<id>`, Korean name, English name, work hours needed to unlock, and creator name. Put characters with longer unlock times further down the list.

   ```rust
   friend!("fox", "여우", "Fox", 500, "Your name"),
   ```

3. Run `cargo test`. If anything breaks the specs, the test reports which frame is wrong and why.
4. Once it passes, open a PR with the details above. See [CONTRIBUTING.md](../CONTRIBUTING.md#contributing-to-pawmill) for PR guidelines.
