# wedget 배포 파일 만들기: release 빌드 → 설치 파일(Inno Setup 7) + 포터블 zip을 ..\..\dist에.
# 필요: Inno Setup 7(ISCC.exe). 새 크레이트·네트워크 없이(cargo --offline).
# 오류는 각 단계의 종료 코드로 본다(Windows PowerShell 5.1은 cargo의 진행 메시지(stderr)를 오류로 바꾼다).
$app = Split-Path $PSScriptRoot -Parent
$dist = Join-Path (Split-Path $app -Parent) "dist"
$version = (Select-String -Path "$app\Cargo.toml" -Pattern '^version\s*=\s*"([^"]+)"').Matches[0].Groups[1].Value
$iscc = @("$env:LOCALAPPDATA\Programs\Inno Setup 7\ISCC.exe", "C:\Program Files\Inno Setup 7\ISCC.exe", "C:\Program Files (x86)\Inno Setup 7\ISCC.exe") | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw "Inno Setup 7(ISCC.exe)을 찾지 못했다" }

Push-Location $app
try { cargo build --release --offline; if ($LASTEXITCODE) { throw "cargo build 실패" } } finally { Pop-Location }

New-Item -ItemType Directory -Force $dist | Out-Null
& $iscc "/DAppVersion=$version" "$PSScriptRoot\wedget.iss"
if ($LASTEXITCODE) { throw "ISCC 실패" }

# 포터블 zip: 실행 파일 + 글꼴 사용권. 설정은 실행하면 %APPDATA%\wedget에 생긴다.
$stage = Join-Path $env:TEMP "wedget-$version-portable"
New-Item -ItemType Directory -Force "$stage\licenses" | Out-Null
Copy-Item "$app\target\release\wedget.exe" $stage -Force
Copy-Item "$app\assets\fonts\Pretendard-LICENSE.txt", "$app\assets\fonts\SUIT-LICENSE.txt" "$stage\licenses" -Force
Compress-Archive -Path "$stage\*" -DestinationPath "$dist\wedget-$version-portable.zip" -Force -ErrorAction Stop

Get-ChildItem $dist -File | ForEach-Object { "{0}  {1:N1} MB  SHA256 {2}" -f $_.Name, ($_.Length / 1MB), (Get-FileHash $_.FullName).Hash }
