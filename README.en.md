<h1 align="center">PawMill</h1>

<p align="center">A free, open-source Windows app that automatically tracks how many hours you work on your PC each day.</p>

<p align="center">
  <a href="https://github.com/JungMK0720/PawMill/releases"><img src="https://img.shields.io/github/v/release/JungMK0720/PawMill?label=version&color=1F8A84" alt="Latest version"></a>
  <img src="https://img.shields.io/badge/Windows-11-5B4A6B" alt="Windows 11">
  <img src="https://img.shields.io/badge/memory-about_2_MB-1F8A84" alt="About 2 MB of memory">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-E8A33D" alt="GPL-3.0"></a>
</p>

<p align="center"><a href="README.md">한국어</a> · English · <a href="README.ja.md">日本語</a> · <a href="README.zh.md">中文</a></p>

<p align="center">
  <img src="docs/cast.en.png" width="840" alt="Fourteen pixel-art animals in two rows of seven, each doing a different workout. Top row, left to right: a dog on a treadmill, a rabbit hiking, a pig cycling, a chicken on a stair climber, a monkey doing pull-ups, a tiger doing deadlifts, and a Maltese spinning a hula hoop. Bottom row, left to right: a poodle jumping rope, a sheep doing push-ups, a horse on a rowing machine, a cow doing a bench press, a rat doing dumbbell curls, a snake doing squats, and a dragon hitting a punching bag">
</p>

Track your workday automatically with no start or stop button. As your hours add up, new pixel-art animals, workouts, and skins unlock in your collection.

- The animal on screen works out while you work, moves slowly during short breaks, and falls asleep when you are away for a while. If you use excluded apps like YouTube or games, it sits down to rest.
- The display under the animal shows today's work time, such as "TODAY 3:42".
- On first launch, it asks whether to start with Windows.
- Windows only (tested on Windows 11). The interface is available in Korean, English, Japanese, and Simplified Chinese (Japanese and Chinese are trial translations).

## Download

1. Open the **[latest release page](https://github.com/JungMK0720/PawMill/releases/latest)** and download `pawmill.exe`. It is a single file that needs no installation.
2. Move the file to a folder you plan to keep it in, then run it. Auto-start remembers that location.
3. The first time you run it, you may see a "Windows protected your PC" warning. The app does not have Windows code signing to verify the developer. If you downloaded the file from the page above, click `More info` → `Run anyway`.

Note: New versions download automatically and apply the next time you run the app. In Settings under `General`, clicking `Check for updates now` looks for a new version right away, and if one is available, the app downloads it and restarts.

## Features

- **Lightweight.** Uses about 2 MB of memory during normal use, as shown in Task Manager.
- **Stays out of the way.** Clicks pass right through the animal on screen to the window behind it, and it hides automatically during full-screen mode.
- **No install needed.** Runs as a single executable file with no login and no server.
- **Statistics window.** View totals for today, this week, this month, and all time, plus a 7-day chart and hourly activity. You can remove mistakenly counted time (you cannot add time manually) and export your records as CSV. Save this week's work time and your currently selected animal to your PC as a single PNG picture. Click `Save week as picture…` in the stats window to save it; the app never uploads or sends it anywhere.
- **Multi-PC sync (off by default).** Pick a sync folder that appears as a regular folder on your PC, such as OneDrive, Google Drive, or Dropbox, to merge your logs. Time spent on two PCs at once is counted only once.
- **Customizable.** Pair any unlocked animal with any unlocked workout, and use skins to change the colors of the windows and workout equipment. If Windows is in dark mode, the Night skin applies automatically, and you can turn this off in settings. You can also make your own skin in Notepad ([Making a skin](docs/SKINS.md#making-a-skin)).

| Collection | Statistics | Settings (Night skin) |
| :---: | :---: | :---: |
| <img src="docs/images/en-dex.png" width="250" alt="Collection window with Friends, workouts, and skins tabs at the top and Dogs, Farm, and Wild and mythical categories underneath. The Friends tab is open to Dogs, showing Dog, Maltese, and Poodle cards side by side with Maltese selected and one empty To Be Opened card below them."> | <img src="docs/images/en-stats.png" width="250" alt="Statistics window showing today, weekly, monthly, and total hours with a 7-day chart and hourly activity"> | <img src="docs/images/en-settings.png" width="250" alt="Settings window using the Night skin, showing idle threshold settings and the last 7 days calculated for each threshold"> |

## Collection

New animals, workouts, and skins unlock as your total work hours add up. Click a card in the collection to choose what to use. The Friends tab is split into three categories (Dogs, Farm, and Wild and mythical), and clicking one shows only the animals in that category. Anything you unlock stays unlocked even if you delete your records.

| Type | From the start | Unlocked by total hours |
| --- | --- | --- |
| Animals | Dog, Maltese, Poodle | Rabbit 10h, Pig 30h, Chicken 100h, Cow 300h, Sheep 500h, Horse 750h, Monkey 1,000h, Rat 1,500h, Snake 2,000h, Tiger 2,500h, Dragon 3,000h |
| Workouts | Treadmill | Hiking 5h, Jump rope 15h, Cycling 20h, Hula hoop 40h, Push-ups 60h, Stair climber 75h, Dumbbell curls 125h, Pull-ups 150h, Squats 175h, Deadlifts 250h, Punching bag 350h, Rowing machine 400h, Bench press 600h |
| Skins | Classic, Night | Blossom 50h, Winter 200h |

Unlock every animal to complete the twelve animals of the East Asian zodiac. The `To Be Opened` slot is open so anyone can create and contribute a new animal or skin.

## How time is counted

| Activity | Counted? |
| --- | --- |
| Typing, clicks, mouse movement, scrolling | Counted |
| Hands off for 5 minutes or less | Counted |
| Away for more than 5 minutes | Whole break excluded |
| Reading a PDF with no input | Counted up to 10 minutes; excluded entirely if longer |
| Video call with no input | Counted up to 60 minutes |
| YouTube, Netflix, games | Excluded |
| Screen lock, sleep | Stops immediately |

- For example, if you pause to think for 4 minutes and come back, all 4 minutes count. If you are away for 20 minutes, all 20 minutes are excluded.
- Games are detected from game install folders such as Steam. You can add any missed games in settings.
- A new day starts at 4 a.m., so late-night work stays on the same day.
- You can change the time thresholds in settings, and past records are recalculated.
- You can also edit app categories (excluded apps, reading apps, and meeting apps) in settings. Those changes apply from that point on.

## How to use

Just leave PawMill running in the background. When you need to check or adjust something, use the controls below.

| Action | How |
| --- | --- |
| Check this week's hours and time left until the next unlock | Hover over the animal on screen |
| Change the animal, workout, or skin | Open `Collection` from the tray menu and click a card |
| Move the animal | Hold `Ctrl+Alt` and drag |
| Resize (75% to 400%) | Hold `Ctrl+Alt` and scroll or drag a corner |
| Hide or show | Press `Ctrl+Alt+D` (changeable in settings) |

Collection, statistics, settings, pause, and quit are in the tray icon menu on the right side of the taskbar. If you do not see the icon, click `^` on the taskbar.

## Privacy

- PawMill does not collect or store keystrokes, app names, window titles, or screenshots.
- The only records it keeps are when you worked and when you rested, saved on your PC. Nothing is sent to the developer.
- If you turn on multi-PC sync, the same records are also saved to the folder you choose.
- The app connects to the internet only to check for and download updates, and you can turn this off in settings. See the [Privacy policy](docs/PRIVACY.md#privacy-policy) for details.

## Build from source

You need Windows and [Rust](https://rustup.rs).

1. Download the [repository](https://github.com/JungMK0720/PawMill).
2. Run `cargo build --release` inside the repository folder.
3. The single file `target\release\pawmill.exe` is all you need to run PawMill.

## Contributing

- **Characters:** One image and one line of code are enough to add a new animal. If you do not code, just post the image in an issue. You can drag an image file onto `pawmill.exe` to preview it on the treadmill. See [Adding a character](docs/CHARACTERS.md#adding-a-character) for details.
- **Skins:** One text file listing colors is enough to add a new skin. If you do not code, just post its contents in an issue. See [Making a skin](docs/SKINS.md#making-a-skin) for details.
- **Translations:** Japanese and Chinese are trial translations. Let us know in an issue if anything reads awkwardly, and we will fix it.
- **Bugs and ideas:** Post them on [GitHub Issues](https://github.com/JungMK0720/PawMill/issues).
- **Code:** Read the [Contributing guide](CONTRIBUTING.md#contributing-to-pawmill) first.
- **Background and decisions:** See the [Project plan](docs/PLAN.md) (Korean only).

## Sponsoring

Sponsoring is optional: every feature is free without it, and it doesn't unlock any extra features or animals. It goes through [GitHub Sponsors](https://github.com/sponsors/JungMK0720) and requires a GitHub account; starting in 1.2.1, the `Sponsor` button under `About` in the app's settings opens the same page.

## License

- **Code:** GPL-3.0 ([LICENSE](LICENSE))
- **Character art (images in `art/` and `docs/`):** CC BY 4.0 ([art/LICENSE](art/LICENSE))
- **Third-party notices:** [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt)

## Use of generative AI

Generative AI was used for this app's code, documentation, and Japanese and Chinese translations. The default character and skin images were made with AI, and their backgrounds and colors were cleaned up afterward.
