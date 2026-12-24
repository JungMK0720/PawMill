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

## 직접 빌드하기

Windows와 [Rust](https://rustup.rs)가 필요합니다.

```
cargo run --release
```

`Ctrl+Alt+D`로 숨기고 다시 띄웁니다. 위치와 크기는 트레이 메뉴의 `위치와 크기`나 `Ctrl+Alt`를 누른 상태에서 바꿉니다. 끌면 옮겨지고, 휠이나 모서리로 75~400%까지 조절합니다.

## 라이선스

- **코드:** [GPL-3.0](LICENSE)
- **캐릭터 그림(`art/`, `docs/cast.gif`):** [CC BY 4.0](art/LICENSE)
- **함께 들어간 외부 코드:** [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt)

기본 캐릭터 그림은 생성형 AI로 만든 뒤 배경과 색을 정리한 것입니다.
