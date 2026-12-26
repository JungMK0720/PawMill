# 보안 문제 알리기

[English](#reporting-a-security-issue)

보안 문제는 공개 이슈에 적지 말고 [비공개 양식](https://github.com/JungMK0720/PawMill/security/advisories/new)으로 알려 주세요. 저장소 주인만 볼 수 있습니다.

## 고치는 버전

가장 최근에 배포한 버전만 고칩니다. 이전 버전을 쓰고 있다면 최신 버전으로 올려 주세요.

## 함께 적어 주실 내용

- 총총 앱 버전과 Windows 버전
- GitHub판인지 Microsoft Store판인지
- 문제를 다시 일어나게 하는 방법과 생길 수 있는 피해

기록 파일(`records.txt` 등)에는 일한 시각이 담겨 있으니 올리지 마세요.

## 특히 알려 주시면 좋은 문제

- 서명을 확인하는 자동 업데이트(GitHub판)를 속여 다른 파일을 받게 하는 방법
- 연동 폴더, 백업, 스킨, 그림 파일을 조작해 앱이 뜻하지 않은 일을 하게 하는 방법
- [개인정보 처리방침](docs/PRIVACY.md)과 다르게 정보를 저장하거나 보내는 문제

## 보안 문제로 보지 않는 것

- 자기 PC의 기록이나 설정을 직접 고쳐 동물을 여는 것. 막지 않기로 한 설계입니다.
- GitHub판을 처음 실행할 때 나오는 "Windows의 PC 보호" 경고. 앱을 만든 곳을 확인하는 Windows용 코드 서명이 없어서 나옵니다.

## 처리 방법

확인한 뒤 같은 양식에서 답합니다. 고친 버전을 배포한 뒤에 내용을 공개하므로, 그 전까지는 공개하지 말아 주세요.

원하시면 찾은 분의 이름을 적습니다. 상금은 없습니다. 혼자 관리하고 있어 답이 며칠 늦을 수 있으며, 날짜는 약속하지 않습니다.

---

# Reporting a security issue

[한국어](#보안-문제-알리기)

Do not post security issues publicly. Use the [private form](https://github.com/JungMK0720/PawMill/security/advisories/new) instead, which only the repository owner can see.

## Supported versions

Only the latest release gets security fixes. If you use an older version, please update to the latest one.

## What to include

- Your PawMill version and Windows version
- Whether you use the GitHub version or the Microsoft Store version
- Steps to reproduce the issue and the harm it could cause

Do not attach record files (such as `records.txt`), because they contain the times you worked.

## Especially helpful reports

- Ways to trick the signature-checked auto-updater (GitHub version) into downloading a different file
- Ways to tamper with sync folders, backups, skins, or image files so the app does something unintended
- Cases where data is stored or sent differently from the [privacy policy](docs/PRIVACY.md#privacy-policy)

## What is not a security issue

- Editing records or settings on your own PC to unlock animals. This is allowed by design.
- The "Windows protected your PC" warning when first running the GitHub version. It appears because the app has no Windows code signing to verify its publisher.

## How reports are handled

Reports are reviewed and answered in the same form. Details are made public only after a fix is released, so please keep them private until then.

You can be credited by name if you like. There is no bounty or cash reward. One person maintains this repository, so replies may take a few days, and no dates are promised.
