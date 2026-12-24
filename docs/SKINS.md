# 스킨 만들기

[English](#making-a-skin)

총총 1.1.0부터 나만의 색으로 앱을 꾸밀 수 있습니다. 메모장으로 글 파일 하나만 고치면 됩니다.

![도감의 스킨 탭 화면. 기본, 밤, 벚꽃, 겨울 스킨 카드가 보입니다.](images/ko-skins.png)

스킨은 창(도감, 통계, 설정)과 알림창의 색, 러닝머신 같은 운동 기구와 시간판, 말풍선의 색, 알림창 그림을 바꿉니다. 동물 그림은 바뀌지 않습니다. 동물은 [CHARACTERS.md](CHARACTERS.md)를 보세요.

## 내 PC에서 만들어 쓰기

1. 설정 창의 `화면`에서 `스킨 폴더 열기`를 누릅니다.
2. 열린 폴더 안에 새 폴더를 만듭니다. 이름은 `ocean`처럼 자유롭게 짓되, 기본 스킨 이름표(`paper`, `night`, `blossom`, `winter`)는 쓸 수 없습니다.
3. 그 폴더에 `skin.txt`를 만들어 색을 적고, 메모장에서 UTF-8로 저장합니다.
4. 설정으로 돌아와 스킨 목록을 펼치면 새 스킨이 보입니다. 고르면 앱을 다시 켜지 않아도 바로 입혀집니다.

직접 만든 스킨은 시간을 채우지 않아도 바로 쓸 수 있습니다. 도감에는 나오지 않고 설정에서 고릅니다. 색을 고친 뒤에는 다른 스킨을 골랐다가 다시 고르면 바뀐 색이 보입니다.

## 예시 `skin.txt`

```text
name = 바다
name_en = Ocean

# 창의 색
back = #EFF8FB
ink = #16324A
faint = #4F6E85
accent = #0E7490
paper = #FFFFFF
line = #C5DDE8

# 운동 기구의 색 (없어도 됩니다)
gear_metal = #7FA3B8
gear_dark = #4B6C82
gear_point = #FF8A5C
gear_belt = #24384A
gear_screen = #0C2230
gear_digit = #8CF0E0
```

- 한 줄에 `이름 = #RRGGBB`(여섯 자리 색상 코드) 하나씩 적고, `#`으로 시작하는 줄은 설명이라 앱이 읽지 않습니다.
- `name`은 한국어 화면, `name_en`은 다른 언어 화면에 보이는 이름입니다. 30자까지 적을 수 있고, 하나만 적어도 됩니다.
- 모르는 이름은 건너뛰고, 잘못 적은 색은 그 색만 기본 스킨의 색을 씁니다. 앱이 멈추지 않습니다.

## 창의 색

| 필수 | 바뀌는 곳 | 자동 (비우면 필수 색을 섞어 만듦) | 바뀌는 곳 |
| --- | --- | --- | --- |
| `back` | 창의 바탕 | `side` | 설정 창의 왼쪽 목록과 잠긴 카드 |
| `ink` | 글자 | `picked` | 목록에서 고른 줄 |
| `faint` | 흐린 글자(설명) | `problem` | 문제를 알리는 글 |
| `accent` | 강조(고른 것, 중요한 버튼, 오늘의 막대) | `bar` | 통계에서 오늘이 아닌 날의 막대 |
| `paper` | 카드와 입력 칸의 바탕 | `track` | 시간대 막대가 놓이는 칸 |
| `line` | 테두리와 구분선 | | |

## 운동 기구의 색

모두 없어도 되며, 적지 않은 색은 기본 색을 씁니다.

| 이름 | 바뀌는 곳 | 이름 | 바뀌는 곳 |
| --- | --- | --- | --- |
| `gear_metal` | 쇠 | `gear_screen` | 시간판의 바탕 |
| `gear_light` | 쇠의 밝은 쪽 | `gear_digit` | 시간 숫자 |
| `gear_dark` | 쇠의 어두운 쪽 | `gear_label` | 시간판의 "오늘" 글자 |
| `gear_point` | 눈에 띄는 색(자전거 뼈대, 바벨 원판) | `gear_leaf` | 등산길의 나무 |
| `gear_belt` | 벨트와 고무 | `gear_grass` | 풀 |
| `gear_shine` | 벨트의 윤기 | `gear_soil` | 흙 |
| `gear_mark` | 벨트의 무늬 | `gear_bubble` | 말풍선의 바탕 |

## 잘 보이는 색 고르기

- 글자(`ink`)와 바탕의 대비는 4.5:1 이상, 흐린 글자(`faint`)는 3:1 이상으로 밝기 차이를 크게 두세요. 기준보다 낮으면 고를 때 "글자가 잘 안 보일 수 있어요"라고 묻지만 그대로 쓸 수 있습니다.
- 어두운 스킨은 `back`과 `paper`를 어둡게, `ink`와 `faint`를 밝게 잡으세요. 창의 제목 표시줄과 스크롤 막대도 함께 어두워집니다.

## 알림창 그림과 나눠 쓰기

- **알림창 그림(선택):** 같은 폴더에 `dialog.png`를 넣으면 알림창에 앉아 있는 강아지 대신 나옵니다. PNG, 투명 배경, 가로세로 104픽셀 이하를 권합니다. 더 크면 줄여서 보여 주고, 한 변이 1024픽셀이나 용량이 2MB를 넘으면 쓰지 않습니다.
- **나눠 주고 받기:** 스킨 폴더를 압축해 보내면 받은 사람이 풀어 자기 스킨 폴더에 넣으면 됩니다. 앱은 `skin.txt`의 이름과 색, `dialog.png` 그림만 읽으므로 스킨으로 프로그램을 실행할 수 없습니다. 스킨 폴더에 넣은 스킨은 목록에 50개까지 보입니다.

## 앱에 보태기

마음에 드는 스킨은 누구나 앱에 보탤 수 있습니다. 앱에 들어가면 도감에 제작자 이름이 나오고, 다른 사람도 작업시간을 채워 열 수 있습니다. 코드를 모르면 [이슈 만들기 페이지](https://github.com/JungMK0720/PawMill/issues/new/choose)에서 `스킨 보내기`를 골라 `skin.txt` 내용과 그림을 올리세요.

코드로 보내려면 아래 순서로 PR을 여세요. 규칙은 [CONTRIBUTING.md](../CONTRIBUTING.md)를 참고하세요.

1. `art/skins/이름표/`에 `skin.txt`를 둡니다. 이름표는 `ocean`처럼 영어 소문자로 짓습니다. 그림이 있으면 `dialog.png`도 함께 두며, 이때는 104×104픽셀을 넘으면 안 됩니다.
2. `src/skin.rs`의 `SKINS`에 이름표, 한국어 이름, 영어 이름, 해금 시간(시간 단위 누적 작업시간), 제작자 이름 순서로 한 줄을 더합니다. 오래 일해야 열리는 스킨일수록 아래쪽에 둡니다. 그림이 있으면 끝에 `dialog`를 붙이며, 아래 두 줄 중 하나만 적습니다.

   ```rust
   skin!("ocean", "바다", "Ocean", 400, "제작자 이름"),
   skin!("ocean", "바다", "Ocean", 400, "제작자 이름", dialog),
   ```
3. 해금 시간은 다른 동물, 운동, 스킨과 겹치지 않게 정합니다. 지금 쓰는 시간은 5, 10, 20, 30, 50, 75, 100, 150, 200, 250, 300, 500, 750, 1000, 1500, 2000, 2500, 3000입니다.
4. `cargo test`를 실행합니다. 빠진 색, 잘 안 보이는 글자, 큰 그림, 겹치는 시간을 알려 줍니다. 일본어와 중국어 이름이 빠졌다고도 나오지만, 모르면 비워 두고 PR에 적어 주세요. 만드는 사람이 채웁니다.

**라이선스:** 스킨의 색은 코드와 같은 GPL-3.0으로 공개합니다. 그림은 CC BY 4.0(판매 허용)과 CC BY-NC 4.0(판매 금지) 중 하나를 고릅니다. 직접 만든 것만 보내고, 그림에 생성형 AI를 썼다면 적어 주세요.

---

# Making a skin

[한국어](#스킨-만들기)

Starting in PawMill 1.1.0, you can give the app your own colors. All it takes is one text file edited in Notepad.

![The skins tab in the collection showing the Classic, Night, Blossom, and Winter skin cards.](images/en-skins.png)

A skin changes the colors of the windows (collection, stats, and settings), dialogs, gear such as the treadmill, the timer screen, and the speech bubble, plus the dialog image. Animal sprites stay the same. See [CHARACTERS.md](CHARACTERS.md) for animals.

## Make one on your PC

1. Open settings, go to `Appearance`, and click `Open skin folder`.
2. Create a new folder inside it. Pick any name like `ocean`, except the built-in skin IDs: `paper`, `night`, `blossom`, and `winter`.
3. Create `skin.txt` in that folder, add your colors, and save it as UTF-8 in Notepad.
4. Go back to settings and open the skin list. Pick your new skin and it applies right away without restarting the app.

Custom skins work right away without unlocking hours. They appear in settings instead of the collection. After editing colors, switch to another skin and back to see your changes.

## Example `skin.txt`

```text
name = 바다
name_en = Ocean

# Window colors
back = #EFF8FB
ink = #16324A
faint = #4F6E85
accent = #0E7490
paper = #FFFFFF
line = #C5DDE8

# Gear colors (optional)
gear_metal = #7FA3B8
gear_dark = #4B6C82
gear_point = #FF8A5C
gear_belt = #24384A
gear_screen = #0C2230
gear_digit = #8CF0E0
```

- Put one `key = #RRGGBB` entry (a six-digit color code) per line. Lines starting with `#` are comments and ignored.
- `name` is shown in Korean and `name_en` in other languages. Each allows up to 30 characters, and one is enough.
- Unknown keys are skipped, and a bad color value falls back to the default skin for that key only. The app will not crash.

## Window colors

| Required | What it colors | Auto (mixed if left out) | What it colors |
| --- | --- | --- | --- |
| `back` | Window background | `side` | Settings sidebar and locked cards |
| `ink` | Text | `picked` | Selected row in a list |
| `faint` | Muted text (descriptions) | `problem` | Error or warning text |
| `accent` | Highlights (selection, main buttons, today's bar) | `bar` | Past-day bars in stats |
| `paper` | Card and input backgrounds | `track` | Hourly bar track |
| `line` | Borders and dividers | | |

## Gear colors

Every gear color is optional. Any you leave out stays at the default color.

| Key | What it colors | Key | What it colors |
| --- | --- | --- | --- |
| `gear_metal` | Metal | `gear_screen` | Timer screen background |
| `gear_light` | Metal highlights | `gear_digit` | Timer digits |
| `gear_dark` | Metal shadows | `gear_label` | "Today" label on the timer screen |
| `gear_point` | Accent parts (bike frame, barbell plates) | `gear_leaf` | Trees on the hiking trail |
| `gear_belt` | Belt and rubber | `gear_grass` | Grass |
| `gear_shine` | Belt sheen | `gear_soil` | Soil |
| `gear_mark` | Belt markings | `gear_bubble` | Speech bubble background |

## Pick easy-to-read colors

- Aim for strong brightness contrast: at least 4.5:1 for text (`ink`) and 3:1 for muted text (`faint`). If contrast is lower, the app asks "This skin may be hard to read" when you pick it, though you can still use it.
- For a dark skin, set `back` and `paper` to dark colors and `ink` and `faint` to light ones. The window title bar and scrollbars turn dark as well.

## Dialog image and sharing

- **Dialog image (optional):** Put `dialog.png` in the same folder to replace the sitting dog in dialogs. A transparent PNG at 104×104 pixels or smaller is recommended. Larger images are scaled down, and anything over 1024 pixels on either side or over 2MB is ignored.
- **Sharing:** Zip your skin folder to send it; others unzip it into their own skin folder. PawMill reads only the name and colors from `skin.txt` plus `dialog.png`, so a skin cannot run code. Up to 50 custom skins appear in the list.

## Add a skin to PawMill

Anyone can share a favorite skin for inclusion in the app. Accepted skins credit the creator in the collection and unlock as people log work hours. If you do not code, open the [new issue page](https://github.com/JungMK0720/PawMill/issues/new/choose), choose `Share a skin`, and submit your `skin.txt` and optional image.

To send a pull request (PR) instead, follow these steps and the rules in [CONTRIBUTING.md](../CONTRIBUTING.md):

1. Put `skin.txt` in `art/skins/id/`, using a lowercase English ID like `ocean`. If you include `dialog.png`, keep it at 104×104 pixels or smaller.
2. Add one line to `SKINS` in `src/skin.rs` with the ID, Korean name, English name, total work hours needed to unlock it, and creator name. Place higher-hour skins lower in the list. Add `dialog` at the end only if you included an image, and pick just one of the two lines below:

   ```rust
   skin!("ocean", "바다", "Ocean", 400, "Creator name"),
   skin!("ocean", "바다", "Ocean", 400, "Creator name", dialog),
   ```
3. Choose an unlock hour that does not match any existing animal, exercise, or skin. Taken values: 5, 10, 20, 30, 50, 75, 100, 150, 200, 250, 300, 500, 750, 1000, 1500, 2000, 2500, 3000.
4. Run `cargo test`. It flags missing colors, low contrast, oversized images, and duplicate unlock hours. It also warns about missing Japanese and Chinese names; leave them blank and note it in your PR if you do not know them, and the maintainer will fill them in.

**License:** Skin colors use GPL-3.0, matching the code. For images, pick either CC BY 4.0 (commercial use allowed) or CC BY-NC 4.0 (non-commercial only). Submit only your own work, and note if you used generative AI for the image.
