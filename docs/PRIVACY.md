# 개인정보 처리방침

[English](#privacy-policy) · 마지막 수정: 2026-12-24

총총(PawMill)은 개발자에게 아무 정보도 보내지 않습니다. 계정, 서버, 광고, 사용 통계가 없고 기록은 모두 내 PC에 있습니다.

## 저장하는 것

| 내용 | 파일 |
|---|---|
| 작업한 구간의 시작·끝 시각과 종류(일반, 읽기, 회의) | `records.txt`, `live.txt` |
| 지운 구간 | `erased.txt` |
| 창 위치와 크기, 고른 동물, 열린 동물 수 | `state.txt` |
| 설정과 직접 추가한 앱 분류 규칙 | `config.txt` |
| 연동할 때 PC를 구별하는 무작위 번호 | `pc.txt` |
| 연동한 다른 PC의 기록 사본 | `peers` 폴더 |

`%LOCALAPPDATA%\PawMill`에 저장합니다. 실행 파일 옆에 `data` 폴더를 만들어 두면 그곳에 저장합니다.

## 읽지만 저장하지 않는 것

작업인지 판단하려고 마지막 입력 시각, 맨 앞에 있는 앱의 실행 파일 경로, 브라우저의 창 제목을 읽습니다. 판단한 뒤 바로 버리고, 저장하거나 전송하지 않습니다. 어떤 키를 눌렀는지와 화면 내용은 읽지 않습니다.

## 인터넷을 쓰는 때

- **업데이트 확인:** GitHub에서 받은 앱은 하루 한 번 GitHub에서 새 버전을 확인합니다. 웹사이트에 접속할 때처럼 GitHub가 IP 주소를 볼 수 있습니다. 설정에서 끌 수 있습니다. Microsoft Store에서 설치한 앱은 접속하지 않습니다.
- **여러 PC 연동:** 기본은 꺼져 있습니다. 켜면 고른 폴더에 위 기록의 사본을 두며, 그 폴더를 동기화하는 서비스의 방침을 따릅니다.

## 지우는 방법

설정의 `전체 삭제`로 작업 기록을 지웁니다. 앱을 없앨 때는 실행 파일과 위 폴더를 지우면 됩니다. `Windows 시작 시 실행`을 켰다면 먼저 꺼 주세요. 연동했다면 고른 폴더 안의 `PawMill` 폴더도 지웁니다.

## 문의

[GitHub Issues](https://github.com/JungMK0720/PawMill/issues)에 남겨 주세요. 방침이 바뀌면 이 문서를 고치며, 바뀐 내용은 GitHub에서 모두 볼 수 있습니다.

---

# Privacy policy

Last updated: December 24, 2026

PawMill sends nothing to its developer. There are no accounts, servers, ads, or analytics, and your records stay on your PC.

## What it stores

| Data | File |
|---|---|
| Start and end times of your work, and the type (general, reading, meeting) | `records.txt`, `live.txt` |
| Times you deleted | `erased.txt` |
| Window position and size, your chosen friend, and how many friends are unlocked | `state.txt` |
| Settings and any app rules you add | `config.txt` |
| A random number that tells your PCs apart when syncing | `pc.txt` |
| Copies of records from your other synced PCs | `peers` folder |

These files are kept in `%LOCALAPPDATA%\PawMill`, or in a `data` folder next to the app if you create one.

## What it reads but never stores

To decide whether you are working, PawMill reads the time of your last input, the path of the app in front, and the title of your browser window. It discards them right away and never saves or sends them. It never reads which keys you press or what is on your screen.

## When it uses the internet

- **Update check:** The version from GitHub checks GitHub for a new release once a day. As with any website, GitHub can see your IP address. You can turn this off in Settings. The Microsoft Store version never connects.
- **Syncing PCs:** Off by default. If you turn it on, copies of the records above are kept in the folder you choose, under the privacy policy of whatever service syncs that folder.

## Deleting your data

Use `Delete all` in Settings to erase your work records. To remove the app, delete the program file and the folder above. If you turned on `Start with Windows`, turn it off first. If you used syncing, also delete the `PawMill` folder inside the folder you chose.

## Contact

Open an issue on [GitHub](https://github.com/JungMK0720/PawMill/issues). If this policy changes, this page will be updated, and every change is visible on GitHub.
