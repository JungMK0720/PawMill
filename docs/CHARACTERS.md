# 캐릭터 만들기

[English](#adding-a-character)

러닝머신 위에서 달릴 친구를 그려 주세요. 필요한 것은 그림 한 장과 코드 한 줄입니다.

![강아지 시트](../art/characters/dog/sprites.png)

## 그림 규격

| 항목 | 규격 |
|---|---|
| 파일 | `sprites.png`, 가로 1024 × 세로 128픽셀, RGBA PNG |
| 구성 | 128×128 칸 8개. 왼쪽부터 달리기 4장, 걷기 2장, 앉기, 잠자기 |
| 방향 | 모두 오른쪽을 봅니다 |
| 배경 | 투명. 반투명한 픽셀은 쓰지 않습니다(알파는 0 또는 255) |
| 색 | 32색 이하 |
| 발 위치 | 발바닥이 위에서 120번째 줄에 닿게 합니다. 그 아래 8줄은 비워 둡니다 |
| 좌우 여백 | 8픽셀 이상 비워 두면 러닝머신 손잡이와 겹치지 않습니다 |

- 달리기 4장은 0.125초마다 넘어가며 반복됩니다. 네 발이 모두 뜬 장면이 한 장 들어가면 달리는 느낌이 잘 납니다.
- 트레이 아이콘은 앉은 그림의 오른쪽 위 64×64를 잘라 만듭니다. 얼굴이 그 안에 들어오게 그려 주세요.
- 흰 배경과 검은 배경에 모두 올려 보고 테두리에 배경색이 남지 않았는지 확인해 주세요.
- 그림 파일을 `pawmill.exe`에 끌어다 놓으면 러닝머신 위에서 네 동작을 차례로 볼 수 있습니다. 작업시간은 기록되지 않습니다.

## 넣는 방법

1. 그림을 `art/characters/이름표/sprites.png`에 둡니다. 이름표는 `fox`처럼 영어 소문자로 씁니다.
2. `src/friends.rs`의 `FRIENDS`에 한 줄을 더합니다. 해금 시간이 긴 것이 아래로 갑니다.
   ```rust
   friend!("fox", "여우", "Fox", 500, "제작자 이름"),
   ```
3. `cargo test`를 실행합니다. 규격에 맞지 않으면 어느 칸이 왜 틀렸는지 알려 줍니다.

## PR에 적을 것

- **라이선스:** CC BY 4.0(판매 허용)과 CC BY-NC 4.0(판매 금지) 중 하나
- **제작 방법:** 직접 그렸는지, 생성형 AI를 썼는지
- **직접 만든 그림이라는 확인:** 다른 작품의 캐릭터나 남의 그림은 받지 않습니다

권리는 만든 사람에게 있고, 도감에 제작자 이름이 표시됩니다.

---

# Adding a character

Draw a friend to run on the treadmill. All it takes is one image and one line of code.

## Artwork

| | |
|---|---|
| File | `sprites.png`, 1024 × 128 pixels, RGBA PNG |
| Layout | Eight 128×128 frames, left to right: run ×4, walk ×2, sit, sleep |
| Direction | Everyone faces right |
| Background | Transparent, with no semi-transparent pixels (alpha is 0 or 255) |
| Colors | 32 or fewer |
| Feet | Touch the 120th row from the top. Leave the 8 rows below it empty |
| Side margins | Keep 8 pixels clear so the character doesn't overlap the handlebar |

- The run cycle advances every 0.125 seconds. One frame with all feet off the ground makes the run feel lively.
- The tray icon is the top-right 64×64 of the sitting frame, so keep the face inside it.
- Check the image on both white and black to make sure no background color is left around the edges.
- Drop the image onto `pawmill.exe` to see all four moves on the treadmill. No work time is recorded.

## Steps

1. Save the image as `art/characters/<id>/sprites.png`. Use a lowercase English id such as `fox`.
2. Add one line to `FRIENDS` in `src/friends.rs`. Friends that take longer to unlock go further down.
   ```rust
   friend!("fox", "여우", "Fox", 500, "Your name"),
   ```
3. Run `cargo test`. If something is off, it tells you which frame and why.

## In your pull request

- **License:** CC BY 4.0 (sale allowed) or CC BY-NC 4.0 (no sale)
- **How it was made:** drawn by you, or with generative AI
- **Your own work:** no characters from other works, and no one else's art

You keep the rights, and your name appears in the Friends window.
