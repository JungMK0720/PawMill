# PawMill (총총)

> 클릭 없이 하루 작업시간을 재는 동안, 러닝머신 위에서 동물 친구가 달립니다.
>
> A tiny Windows app that tracks your daily work time automatically while a pixel-art animal runs on a treadmill.

![달리고 걷는 다섯 친구](docs/cast.gif)

**아직 개발 중이며 내려받을 수 있는 버전은 없습니다.** (Work in progress, no release yet.)

## 이런 앱을 만들고 있습니다

- **자동 측정:** 시작·종료 버튼이 없습니다. 입력이 있으면 재고, 자리를 비우면 멈춥니다.
- **가벼움:** 메모리 15MB 이하가 목표입니다. 캐릭터만 띄운 시제품은 2MB 미만(전용 작업 집합)이었습니다.
- **도감:** 작업시간이 쌓이면 강아지, 토끼, 돼지, 닭, 소가 차례로 열립니다.
- **개인정보:** 어떤 키를 눌렀는지, 어떤 앱을 썼는지, 창 제목이 무엇인지 저장하지 않습니다. 계정과 서버도 없습니다.

자세한 내용은 [기획서](docs/PLAN.md)에 있습니다.

## 시제품 실행

Windows와 [Rust](https://rustup.rs)가 필요합니다.

```
cd prototype
cargo run --release -- 2 30
```

첫 번째 숫자는 크기(1~3배), 두 번째는 자동으로 꺼질 때까지의 시간(초)입니다. `Ctrl+Alt+D`로 숨기고 다시 띄웁니다.

## 라이선스

- **코드:** [GPL-3.0](LICENSE)
- **캐릭터 그림(`art/`, `docs/cast.gif`):** [CC BY 4.0](art/LICENSE)

기본 캐릭터 그림은 생성형 AI(Google Gemini, Nano Banana)로 만든 뒤 배경과 색을 정리한 것입니다.
