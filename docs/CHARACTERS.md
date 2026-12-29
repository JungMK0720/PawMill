# 캐릭터 만들기

[English](#adding-a-character)

총총의 러닝머신 위를 달릴 새 동물을 만들어 보세요. 코드를 몰라도 기본 그림(`sprites.png`)만 있으면 보낼 수 있습니다. 더 그리고 싶다면 운동 그림(`workouts.png`)도 함께 만들 수 있습니다.

![총총 강아지 캐릭터 그림 8칸을 가로로 이어 붙인 파일. 왼쪽부터 달리기 4장, 걷기 2장, 앉기 1장, 잠자기 1장](../art/characters/dog/sprites.png)

위 강아지 그림이 예시입니다. 아래 규격에 맞춰 같은 배치로 그리면 됩니다.

## 그림 규격

동작 8장을 한 파일에 가로로 이어 붙입니다.

| 항목 | 기준 |
| --- | --- |
| 파일 | `sprites.png`, RGBA 또는 팔레트(색 번호) PNG (팔레트 방식은 파일이 더 작음) |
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

## 더 그리고 싶다면: 운동 그림

1.1.0부터 동물은 러닝머신 말고도 다섯 가지 운동을 합니다. `workouts.png`는 선택 사항입니다. 없으면 그 동물은 러닝머신에서만 달리고, 도감의 운동 카드에는 "아직 그림이 없어요"라고 나옵니다.

![투명한 배경에 가로 4칸, 세로 5줄로 놓인 픽셀아트 강아지 운동 그림으로, 위에서부터 등산, 자전거, 천국의 계단, 턱걸이, 데드리프트 동작이 줄마다 네 장씩 기구 없이 그려져 있고, 봉이나 자전거 뼈대가 앞에 보여야 하는 자리는 비어 있습니다.](../art/characters/dog/workouts.png)

위 강아지 그림이 예시이며, 몸에 비어 있는 곳은 앱이 그리는 기구가 앞에 보이는 자리입니다.

- 파일과 크기: `workouts.png`, 가로 512 × 세로 640픽셀 (128×128픽셀 칸을 가로 4개, 세로 5줄로 배치)
- 파일 형식, 배경, 색 수(32색 이하), 투명도(0 또는 255) 규칙은 기본 그림과 같습니다. 바닥선 규칙은 없습니다.
- 칸 순서: 왼쪽에서 오른쪽으로 동작 1~4
- 기구는 앱이 그리므로 그림에는 동물만 넣습니다. 밑그림 파일([`../art/workouts.png`](../art/workouts.png), 같은 크기와 칸 배치)을 아래에 깔고 그 위에 동물을 그린 뒤, 저장하기 전에 밑그림을 지웁니다.
- 앱은 기구를 먼저 그리고 그 위에 동물을 얹습니다. 봉 뒤의 몸이나 자전거 뼈대 뒤의 다리처럼 기구가 앞에 보여야 하는 자리는 투명하게 비워 둡니다.
- 쉬는 모습(앉기, 잠자기)은 기본 그림을 그대로 씁니다. 운동을 바꿔도 같은 동물로 보이게 머리 크기를 기본 그림과 비슷하게 맞춰 주세요.

| 줄 (위에서부터) | 운동 | 방향 | 네 칸의 자세 |
| --- | --- | --- | --- |
| 1 | 등산 | 오른쪽 | 비탈을 두 발로 오르는 걸음 4장 |
| 2 | 자전거 | 오른쪽 | 안장에 앉아 핸들을 잡고, 발이 칸마다 페달을 따라감 |
| 3 | 천국의 계단 | 오른쪽 | 계단을 번갈아 딛고 올라서는 4장 |
| 4 | 턱걸이 | 정면 | 1 팔을 펴고 매달림 → 4 턱이 봉 위로 (네 칸 모두 몸은 봉 뒤, 손만 봉 앞) |
| 5 | 데드리프트 | 정면 | 1 몸을 굽혀 바닥의 바벨을 잡음 → 4 똑바로 섬 |

정면에서 본 턱걸이는 몸이 철봉 뒤에 놓이고 봉이 얼굴이나 목 앞을 가로지르므로, 네 칸 모두 두 손 사이에서 봉이 지나는 자리를 비워 두고 봉을 쥔 두 손만 봉 위에 그리세요. 봉의 위치는 밑그림 파일에서 확인할 수 있으며, 몸이 봉을 가리면 테스트(`cargo test`)가 실패합니다.

## 미리 보기

[최신 버전 페이지](https://github.com/JungMK0720/PawMill/releases/latest)에서 `pawmill.exe`를 받으면 미리 볼 수 있습니다. 이때 작업시간은 기록되지 않습니다.

- `sprites.png`를 `pawmill.exe`에 끌어다 놓으면 러닝머신 위에서 네 동작을 차례로 보여 줍니다.
- `workouts.png`를 `pawmill.exe`에 끌어다 놓으면 다섯 운동을 차례로 보여 줍니다(쉬는 모습은 강아지로 나옵니다).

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

1. 기본 그림을 `art/characters/이름표/sprites.png`에 둡니다. 이름표는 `fox`처럼 영어 소문자로 씁니다. 운동 그림도 있으면 `art/characters/이름표/workouts.png`에 둡니다.
2. `src/friends.rs`의 `FRIENDS`에 한 줄을 더합니다. 값은 분류, 이름표, 한국어 이름, 영어 이름, 여는 데 필요한 누적 작업시간(시간 단위), 제작자 이름 순서입니다. 분류에는 `Dogs`(도감의 강아지), `Farm`(농장), `Wild`(야생과 전설) 가운데 하나를 적고, 강아지도 농장 동물도 아니면 `Wild`를 고릅니다. 줄은 분류와 상관없이 오래 일해야 열리는 캐릭터일수록 아래쪽에 둡니다.

   ```rust
   friend!(Wild, "fox", "여우", "Fox", 600, "제작자 이름"),
   ```

   운동 그림도 있으면 줄 끝에 `workouts`를 붙입니다.

   ```rust
   friend!(Wild, "fox", "여우", "Fox", 600, "제작자 이름", workouts),
   ```

3. 해금 시간은 다른 동물, 운동, 스킨과 겹치지 않게 정합니다. 지금 쓰는 시간은 5, 10, 20, 30, 50, 75, 100, 150, 200, 250, 300, 500, 750, 1000, 1500, 2000, 2500, 3000입니다.
4. 일본어와 중국어 이름은 몰라도 됩니다. 두 언어 번역은 `src/lang/ja.rs`, `src/lang/zh.rs`에 있는데, 비워 두고 PR에 적어 두면 만드는 사람이 채웁니다.
5. `cargo test`를 실행합니다. 규격에 맞지 않는 칸, 겹치는 해금 시간, 빠진 번역 이름이 있으면 알려 줍니다.
6. 일본어와 중국어 이름 외의 항목을 통과하면 위 내용을 적어 PR을 보냅니다. PR 규칙은 [CONTRIBUTING.md](../CONTRIBUTING.md)에 있습니다.

---

# Adding a character

[한국어](#캐릭터-만들기)

Draw a new animal to run on the treadmill in PawMill. You do not need to write any code, and the base sheet (`sprites.png`) alone is enough to submit. If you want to draw more, you can add workout art (`workouts.png`) as well.

![Eight-frame dog sprite sheet in a horizontal strip: four running frames, two walking frames, one sitting frame, and one sleeping frame](../art/characters/dog/sprites.png)

The dog sheet above is an example included with PawMill. Follow the specs below to lay out your own character the same way.

## Sprite sheet specs

Place eight frames side by side in one horizontal image.

| Item | Requirement |
| --- | --- |
| File | `sprites.png`, RGBA or palette (indexed-color) PNG (palette keeps the file smaller) |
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

## If you want to draw more: workout art

Starting in 1.1.0, animals can do five workouts besides the treadmill. `workouts.png` is optional. Without it, the character runs only on the treadmill, and its workout card in the collection says "No art yet".

![Pixel-art dog workouts on a transparent background in 4 columns and 5 rows, showing Hiking, Cycling, Stair climber, Pull-ups, and Deadlifts from top to bottom, with four poses per row, no equipment, and empty spots where a bar or bike frame should appear in front.](../art/characters/dog/workouts.png)

The dog image above is an example, and the empty spots on the body are where the app draws equipment in front.

- File and size: `workouts.png`, 512 × 640 px (128×128 px frames in a grid of 4 columns by 5 rows)
- File format, background, color limit (32 or fewer), and alpha (0 or 255) follow the same rules as the base sheet. There is no foot line rule.
- Column order: poses 1 to 4 from left to right
- The app draws the equipment, so draw only the animal. Place the guide image ([`../art/workouts.png`](../art/workouts.png), same size and grid layout) on a layer below, draw the animal over it, and delete the guide before saving.
- The app draws the equipment first and places the animal on top. Leave transparent gaps wherever the equipment should show in front, such as where the body sits behind the bar or a leg sits behind the bike frame.
- Resting poses (sitting and sleeping) come from the base sheet. Match the head size to the base sheet so it still looks like the same animal across workouts.

| Row (top to bottom) | Workout | Direction | Poses across frames 1 to 4 |
| --- | --- | --- | --- |
| 1 | Hiking | Right | Four steps walking up a slope on two feet |
| 2 | Cycling | Right | Seated on the saddle holding the handlebars, feet following the pedals in each frame |
| 3 | Stair climber | Right | Four frames stepping up alternating stairs |
| 4 | Pull-ups | Front | 1 hanging with arms straight → 4 chin above the bar (all 4 frames: body behind the bar, only hands in front) |
| 5 | Deadlifts | Front | 1 bending down to grip the barbell on the floor → 4 standing straight |

In the front-view pull-up, the body sits behind the bar as it runs horizontally across the face or neck, so in all four frames leave empty space where the bar passes between the hands, and draw only the gripping hands in front of the bar. You can check where the bar sits in the guide image, and `cargo test` fails if the body covers the bar.

## Previewing your art

Download `pawmill.exe` from the [latest release page](https://github.com/JungMK0720/PawMill/releases/latest) to preview your art. Preview mode does not record any work time.

- Drag `sprites.png` onto `pawmill.exe` to watch all four animations play on the treadmill in order.
- Drag `workouts.png` onto `pawmill.exe` to watch all five workouts play in order (the resting poses show the dog).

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

1. Save your base sheet to `art/characters/<id>/sprites.png`. Use lowercase English letters for `<id>`, such as `fox`. If you also drew workout art, save it to `art/characters/<id>/workouts.png`.
2. Add one line to `FRIENDS` in `src/friends.rs`. The fields are category, `<id>`, Korean name, English name, work hours needed to unlock, and creator name. For the category, enter `Dogs`, `Farm`, or `Wild` to match the collection's "Dogs", "Farm", and "Wild and mythical" sections, and use `Wild` if the character is neither a dog nor a farm animal. Put characters with longer unlock times further down the list, regardless of category.

   ```rust
   friend!(Wild, "fox", "여우", "Fox", 600, "Your name"),
   ```

   If you included workout art, add `workouts` at the end of the line:

   ```rust
   friend!(Wild, "fox", "여우", "Fox", 600, "Your name", workouts),
   ```

3. Pick an unlock time that does not overlap with any other character, workout, or skin. Hours already in use are 5, 10, 20, 30, 50, 75, 100, 150, 200, 250, 300, 500, 750, 1000, 1500, 2000, 2500, and 3000.
4. Japanese and Chinese translations live in `src/lang/ja.rs` and `src/lang/zh.rs`. Leave them blank and note it in the PR so the maintainer can fill them in.
5. Run `cargo test`. It flags frames that break the specs, overlapping unlock hours, and missing translated names.
6. Once everything else passes, open a PR with the details above (leaving Japanese and Chinese names blank is fine if you note it in the PR). See [CONTRIBUTING.md](../CONTRIBUTING.md#contributing-to-pawmill) for PR guidelines.
