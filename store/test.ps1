<#
Date: 26DEC2026
Author: Jung Minkyu
Purpose: 스토어판을 설치해 기록 가져오기, 자동 시작, 기록 폴더, 지우기를 확인

GitHub의 빌린 PC에서만 돌린다. 기록 폴더를 만들고 지우므로 쓰던 PC에서는 실행하지 않는다.
#>
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { throw '자동 검사에서만 실행합니다.' }
Set-Location (Split-Path $PSScriptRoot)

Add-Type @'
using System; using System.Collections.Generic; using System.Runtime.InteropServices; using System.Text;
public static class Win {
    delegate bool Each(IntPtr w, IntPtr p);
    [DllImport("user32.dll")] static extern bool EnumWindows(Each e, IntPtr p);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr w, Each e, IntPtr p);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr w, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr w, StringBuilder s, int n);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowTextW(IntPtr w, StringBuilder s, int n);
    [DllImport("user32.dll")] static extern int GetDlgCtrlID(IntPtr w);
    [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr w, uint m, IntPtr a, IntPtr b);
    static string Class(IntPtr w) { var s = new StringBuilder(64); GetClassNameW(w, s, 64); return s.ToString(); }
    static string Text(IntPtr w) { var s = new StringBuilder(512); GetWindowTextW(w, s, 512); return s.ToString(); }
    public static IntPtr Find(uint pid, string name) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((w, p) => { uint o; GetWindowThreadProcessId(w, out o); if (o == pid && Class(w) == name) found = w; return true; }, IntPtr.Zero);
        return found;
    }
    public static IntPtr Child(IntPtr parent, int id) {
        IntPtr found = IntPtr.Zero;
        EnumChildWindows(parent, (w, p) => { if (GetDlgCtrlID(w) == id) found = w; return true; }, IntPtr.Zero);
        return found;
    }
    public static string All(IntPtr parent) {
        var l = new List<string>(); EnumChildWindows(parent, (w, p) => { l.Add(Text(w)); return true; }, IntPtr.Zero);
        return string.Join(" / ", l);
    }
}
'@

function Wait-For([string]$What, [scriptblock]$Test) {
    for ($i = 0; $i -lt 60; $i++) { $r = & $Test; if ($r -and $r -ne [IntPtr]::Zero) { return $r }; Start-Sleep -Milliseconds 500 }
    throw "기다려도 되지 않음: $What"
}
function Assert-That([bool]$Ok, [string]$What) { if ($Ok) { "통과 $What" } else { throw "실패 $What" } }
function Start-Store {
    Start-Process "shell:AppsFolder\$family!PawMill"
    $script:app = Wait-For '앱이 켜짐' { Get-Process pawmill -ErrorAction SilentlyContinue | Select-Object -First 1 }
}
function Stop-Store {
    $w = Wait-For '앱 창' { [Win]::Find($app.Id, 'PawMill') }
    [void][Win]::PostMessageW($w, 0x10, 0, 0)
    if (-not $app.WaitForExit(15000)) { throw '앱이 끝나지 않음' }
}
function Get-Task { (Get-ItemProperty "$tasks\PawMillStartup" -ErrorAction SilentlyContinue).State }

New-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock' AllowDevelopmentWithoutDevLicense -Value 1 -PropertyType DWord -Force | Out-Null

# GitHub판을 쓰던 PC처럼 기록을 먼저 둔다
$old = "$env:LOCALAPPDATA\PawMill"
New-Item $old -ItemType Directory -Force | Out-Null
$exe = (Resolve-Path target/release/pawmill.exe).Path
Start-Process $exe '--data', $old, '--exit-after', '3' -Wait
Assert-That (Test-Path "$old\config.txt") 'GitHub판이 기록 폴더를 만듦'
$start = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds() - 90000
[IO.File]::WriteAllText("$old\records.txt", "$start $($start + 7200) a`n")
$before = Get-FileHash "$old\*.txt"

Add-AppxPackage -Register target/store/layout/AppxManifest.xml
$package = Get-AppxPackage JungMinkyu.PawMill
$family = $package.PackageFamilyName
"설치됨 $($package.PackageFullName)"
$new = "$env:LOCALAPPDATA\Packages\$family\LocalState"
$tasks = "HKCU:\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData\$family"

try {
    Start-Store
    $dialog = Wait-For '기록을 가져왔다는 창' { [Win]::Find($app.Id, 'PawMillDialog') }
    "창: $([Win]::All($dialog))"
    Assert-That ((Get-Content "$new\records.txt" -Raw).Contains("$start ")) '예전 기록을 앱 전용 폴더로 가져옴'
    Assert-That ((Get-Task) -notin 2, 4) '묻기 전에는 자동 시작이 꺼져 있음'
    [void][Win]::PostMessageW($dialog, 0x111, 6, [Win]::Child($dialog, 6))
    Start-Sleep 5
    "창이 닫힘: $([Win]::Find($app.Id, 'PawMillDialog') -eq [IntPtr]::Zero)"
    Get-ChildItem $tasks -Recurse -ErrorAction SilentlyContinue | Out-String | Write-Host
    reg query 'HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel' /s /f PawMillStartup | Out-String | Write-Host
    [void](Wait-For '자동 시작이 켜짐' { (Get-Task) -eq 2 })
    "통과 '함께 시작'을 누르면 Windows의 시작 작업이 켜짐"
    Start-Sleep 3
    Stop-Store

    Start-Store
    Start-Sleep 4
    Assert-That ([Win]::Find($app.Id, 'PawMillDialog') -eq [IntPtr]::Zero) '두 번째부터는 묻지 않음'
    Stop-Store
    Assert-That (Test-Path "$new\state.txt") '상태를 앱 전용 폴더에 저장함'
    $after = Get-FileHash "$old\*.txt"
    Assert-That (-not (Compare-Object $before $after -Property Path, Hash)) 'GitHub판의 기록은 바뀌지 않음'
    Assert-That (-not (Test-Path "$($package.InstallLocation)\pawmill.exe.update")) '스스로 업데이트하지 않음'
} finally {
    Get-Process pawmill -ErrorAction SilentlyContinue | Stop-Process -Force
    Remove-AppxPackage $package.PackageFullName
}
Assert-That (-not (Test-Path $new)) '앱을 지우면 앱 전용 기록도 지워짐'
Assert-That (Test-Path "$old\records.txt") 'GitHub판의 기록은 남아 있음'
