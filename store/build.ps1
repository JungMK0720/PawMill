<#
Date: 26DEC2026
Author: Jung Minkyu
Purpose: 배포 빌드로 Microsoft Store에 올릴 MSIX 묶음 만들기

먼저 cargo build --release를 실행한다. Windows SDK(makepri, makeappx)가 필요하다.
사용법: pwsh store/build.ps1 [-Out 폴더]
결과: <Out>/layout (묶기 전 파일), <Out>/PawMill-<버전>.msix
서명은 하지 않는다. 스토어가 다시 서명한다.
#>
param([string]$Out = "target/store")
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)

$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\makeappx.exe" |
    Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
if (-not $sdk) { throw 'Windows SDK를 찾지 못했습니다.' }
function Invoke-Sdk([string]$Tool) {
    & (Join-Path $sdk.DirectoryName $Tool) @args
    if ($LASTEXITCODE) { throw "$Tool 실패: $LASTEXITCODE" }
}

$version = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "(\d+\.\d+\.\d+)"').Groups[1].Value
$exe = (Get-Item target/release/pawmill.exe).VersionInfo.FileVersion
if ($exe -ne $version) { throw "실행 파일은 $exe, Cargo.toml은 $version 입니다. 다시 빌드하세요." }

$layout = Join-Path $Out 'layout'
if (Test-Path $layout) { Remove-Item $layout -Recurse -Force }
New-Item $layout -ItemType Directory -Force | Out-Null
$layout = (Resolve-Path $layout).Path
Copy-Item target/release/pawmill.exe, LICENSE, THIRD-PARTY-NOTICES.txt $layout
Copy-Item store/Assets $layout -Recurse
$manifest = Get-Content store/AppxManifest.xml -Raw
$manifest.Replace('Version="0.0.0.0"', "Version=`"$version.0`"") | Set-Content "$layout/AppxManifest.xml" -Encoding utf8

# 언어별 이름과 배율별 아이콘을 찾는 목록. 글 원본은 묶음에 넣지 않는다
Copy-Item store/Strings $layout -Recurse
$config = Join-Path $Out 'priconfig.xml'
Invoke-Sdk makepri.exe createconfig /cf $config /dq en-US /o
# 언어와 배율마다 파일을 나누지 않고 하나에 모두 넣는다
$xml = [xml](Get-Content $config)
$xml.SelectNodes('//packaging') | ForEach-Object { [void]$_.ParentNode.RemoveChild($_) }
$xml.Save((Resolve-Path $config).Path)
Invoke-Sdk makepri.exe new /pr $layout /cf $config /mn "$layout\AppxManifest.xml" /of "$layout\resources.pri" /o
Remove-Item "$layout/Strings" -Recurse

$msix = Join-Path $Out "PawMill-$version.msix"
Invoke-Sdk makeappx.exe pack /d $layout /p $msix /o
Get-Item $msix | Select-Object Name, Length
