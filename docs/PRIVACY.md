# 개인정보 처리방침

[English](#privacy-policy)

마지막 수정: 2026-12-28

총총(PawMill)은 개발자에게 아무 정보도 보내지 않습니다.
계정, 서버, 광고, 사용 통계 수집이 없으며, 기록은 사용자 PC에 저장합니다.

## 저장하는 정보

기록은 `%LOCALAPPDATA%\PawMill`에 저장합니다. 실행 파일 옆에 `data` 폴더를 만들어 두면 대신 그 폴더를 씁니다.

1.2.0부터 준비 중인 Microsoft Store판은 기록을 `%LOCALAPPDATA%\Packages\JungMinkyu.PawMill_630y6xkvphn44\LocalState`에 저장합니다. 앱을 처음 실행할 때 GitHub판 기록(`%LOCALAPPDATA%\PawMill`)이 있으면 복사해 오며, 원래 기록은 그대로 둡니다.

| 내용 | 파일 또는 폴더 |
| --- | --- |
| 작업 구간의 시작과 끝 시각, 종류(일반, 읽기, 회의) | `records.txt`, `live.txt` |
| 직접 지운 구간 | `erased.txt` |
| 창 위치와 크기, 고른 동물·운동·스킨, Windows가 어두운 모드일 때 밤 스킨을 쓸지, 가장 길었던 누적 작업시간(기록을 지워도 열린 것이 다시 잠기지 않게), 이미 열렸다고 알린 동물·운동·스킨 이름 | `state.txt` |
| 직접 넣은 스킨(색을 적은 글 파일과 그림) | `skins` 폴더 |
| 설정과 직접 추가한 앱 분류 규칙 | `config.txt` |
| 여러 PC를 연동할 때 PC를 구별하는 무작위 번호 | `pc.txt` |
| 연동한 다른 PC의 기록 사본 | `peers` 폴더 |

## 읽지만 저장하지 않는 정보

작업 중인지 판단하려고 아래 세 가지를 읽습니다. 판단이 끝나면 바로 버리고, 저장하거나 전송하지 않습니다.

- 마지막 입력 시각
- 맨 앞에 있는 앱의 실행 파일 경로(파일 위치)
- 브라우저의 창 제목

분류 규칙에 넣을 앱을 쉽게 고를 수 있게, 열려 있는 모든 창의 실행 파일 경로와 창 제목도 읽어 목록으로 보여 줍니다. 설정 창의 `앱 분류`에서 `실행 중인 앱에서 고르기`를 누를 때만 읽습니다. 메뉴를 닫으면 목록은 버리고, 읽은 정보는 전송하지 않습니다. 항목 하나를 골라 `추가`까지 눌러야 그 앱의 파일 이름이 설정에 저장됩니다. 다만 Microsoft Store 앱은 파일 이름으로 구분할 수 없어 대신 창 제목이 저장됩니다. 나머지는 저장하지 않습니다.

어떤 키를 눌렀는지와 화면 내용은 읽지도 않습니다.

## 인터넷을 쓰는 때

### 업데이트 확인

GitHub에서 받은 앱은 하루 한 번 새 버전이 있는지 GitHub에 자동으로 확인하고, 있으면 내려받습니다.
설정의 `일반`에서 `지금 업데이트 확인` 버튼을 누를 때도 바로 확인하고, 새 버전이 있으면 내려받은 뒤 앱이 다시 켜집니다.
이렇게 확인하거나 내려받을 때는 웹사이트를 열 때처럼 GitHub가 IP 주소(인터넷 주소)를 볼 수 있습니다.
자동 확인을 원하지 않으면 설정에서 끌 수 있습니다.
다만 꺼 두어도 버튼은 쓸 수 있으며, 누르면 GitHub에 접속합니다.
Microsoft Store에서 설치한 앱에는 이 버튼이 없고 Store가 업데이트하므로 GitHub에 접속하지 않습니다.

### 여러 PC 연동

기본은 꺼져 있습니다. 켜면 사용자가 고른 폴더에 위 기록의 사본을 둡니다.
앱이 동기화 서비스에 직접 접속하지는 않으며, 그 폴더를 동기화하는 서비스(예: OneDrive)의 방침을 따릅니다.

## 기록과 앱을 지우는 방법

- 작업 기록을 지울 때는 설정에서 `전체 삭제`를 누르세요.
- 앱을 지울 때는 `Windows 시작 시 실행`을 켰다면 먼저 끄고, 실행 파일과 위 저장 폴더를 지우세요. 여러 PC 연동을 썼다면 고른 폴더 안의 `PawMill` 폴더도 지우세요.
- Microsoft Store판을 제거하면 Windows가 스토어판의 기록도 함께 지웁니다. 기록을 남기려면 제거하기 전에 설정의 `데이터` 탭(영어 화면은 `Data`)에서 백업하세요.

## 문의

문의할 내용은 [GitHub 이슈](https://github.com/JungMK0720/PawMill/issues)에 남겨 주세요.
이 방침이 바뀌면 이 문서를 고칩니다. 바뀐 내용은 GitHub에서 모두 볼 수 있습니다.

---

# Privacy policy

[한국어](#개인정보-처리방침)

Last updated: December 28, 2026

PawMill sends nothing to the developer.
There are no accounts, servers, ads, or analytics, and your records are saved on your PC.

## What is saved

PawMill saves its files in `%LOCALAPPDATA%\PawMill`. If you create a `data` folder next to the executable file, it uses that folder instead.

The Microsoft Store version (in preparation starting with 1.2.0) saves your records in `%LOCALAPPDATA%\Packages\JungMinkyu.PawMill_630y6xkvphn44\LocalState`. On first launch, it copies over any existing GitHub version records from `%LOCALAPPDATA%\PawMill` and leaves the originals untouched.

| Data | File or folder |
| --- | --- |
| Start and end times and type of each work session (regular, reading, or meeting) | `records.txt`, `live.txt` |
| Time ranges you erased | `erased.txt` |
| Window position and size; chosen animal, workout, and skin; whether to use the night skin in Windows dark mode; longest total work time (so unlocked items stay unlocked if records are deleted); names of animals, workouts, and skins whose unlocks you were already notified about | `state.txt` |
| Custom skins you added (text files with colors, and images) | `skins` folder |
| Settings and app classification rules you added | `config.txt` |
| Random number used to identify each PC when syncing | `pc.txt` |
| Copies of records from other synced PCs | `peers` folder |

## What is read but not saved

To tell whether you are working, PawMill checks three things. It discards them right after the check without saving or sending them anywhere:

- Time of your last input
- Executable file path of the app in front
- Window title of your browser

To help you pick an app for your rules, PawMill also reads the executable file path and window title of every open window and shows them in a list. This only happens when you click `Choose a running app…` under `App rules` in Settings. PawMill discards the list when you close the menu and does not send any of this information anywhere. It saves an app's file name to your settings only if you pick an item and click `Add`. For Microsoft Store apps, which cannot be told apart by file name, it saves the window title instead. Nothing else is saved.

PawMill does not read which keys you press or what is on your screen.

## When PawMill uses the internet

### Update checks

If you downloaded the app from GitHub, it automatically checks GitHub once a day for a new version and downloads it if one is available.
Clicking `Check for updates now` under `General` in Settings also checks right away, and if a new version is available, the app downloads it and restarts.
Whenever it checks or downloads, GitHub can see your IP address (internet address), just like when you open a website.
You can turn off automatic checks in Settings if you do not want them.
The button still works when automatic checks are off, and clicking it connects to GitHub.
The Microsoft Store version does not include this button and is updated by the Store, so it does not connect to GitHub.

### Syncing across PCs

This feature is off by default. When you turn it on, PawMill places a copy of the records above in the folder you choose.
PawMill does not connect to any sync service directly. That folder follows the policy of the service that syncs it, such as OneDrive.

## How to delete your data

- To clear your work records, choose `Delete all` in settings.
- To remove PawMill, turn off `Start with Windows` first if you enabled it, then delete the executable file and the folder where PawMill saves its files. If you used syncing across PCs, also delete the `PawMill` folder inside the folder you chose.
- When you uninstall the Microsoft Store version, Windows deletes its records along with the app. To keep them, back them up from the `Data` tab in Settings (`데이터` in Korean) before uninstalling.

## Contact

If you have questions, open an issue on [GitHub](https://github.com/JungMK0720/PawMill/issues).
When this policy changes, this document is updated, and all changes are visible on GitHub.
