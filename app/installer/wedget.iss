; wedget 설치 파일(Inno Setup 7). 만들기: build.ps1 (버전은 Cargo.toml에서 읽어 /DAppVersion으로 넘긴다).
; 사용자 범위 설치(관리자 권한 없음, %LOCALAPPDATA%\Programs\wedget), 무서명. 결정: ../../issues/0005-distribution-update.md
#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif

[Setup]
; AppId는 바꾸지 않는다: 업그레이드·제거가 같은 앱으로 알아보는 기준.
AppId={{4E5D3391-8DEA-467A-9AA0-91134234004D}
AppName=wedget
AppVersion={#AppVersion}
AppVerName=wedget {#AppVersion}
AppPublisher=wedget
DefaultDirName={autopf}\wedget
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir=..\..\dist
OutputBaseFilename=wedget-{#AppVersion}-setup
SetupIconFile=..\assets\icon\wedget.ico
UninstallDisplayIcon={app}\wedget.exe
UninstallDisplayName=wedget
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; 실행 중인 wedget은 [Code]에서 먼저 닫고, 그래도 남으면 Windows 다시 시작 관리자가 닫는다.
CloseApplications=yes

[Languages]
Name: "korean"; MessagesFile: "compiler:Languages\Korean.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
korean.AutoStart=Windows를 시작할 때 wedget 실행
english.AutoStart=Start wedget when Windows starts

[Tasks]
Name: "autostart"; Description: "{cm:AutoStart}"; Flags: unchecked

[Files]
Source: "..\target\release\wedget.exe"; DestDir: "{app}"; Flags: ignoreversion
; 실행 파일에 넣은 글꼴의 사용권(SIL OFL 1.1)은 함께 배포해야 한다.
Source: "..\assets\fonts\Pretendard-LICENSE.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "..\assets\fonts\SUIT-LICENSE.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\wedget"; Filename: "{app}\wedget.exe"

[Registry]
; 고른 사람만, 현재 사용자 시작 프로그램에. 제거하면 지운다.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "wedget"; ValueData: """{app}\wedget.exe"""; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\wedget.exe"; Description: "{cm:LaunchProgram,wedget}"; Flags: nowait postinstall skipifsilent

[Code]
const
  Mutex = 'Local\wedget-single-instance';

{ 실행 중인 wedget에 창 닫기(WM_CLOSE)를 보내 스스로 끝나게 하고, 최대 10초 기다린다. 강제 종료는 하지 않는다. }
procedure StopWedget();
var
  Code, I: Integer;
begin
  if not CheckForMutexes(Mutex) then
    Exit;
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/IM wedget.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
  for I := 1 to 50 do
  begin
    if not CheckForMutexes(Mutex) then
      Break;
    Sleep(200);
  end;
  Sleep(300); { 뮤텍스가 풀린 뒤 프로세스가 끝나 파일 잠금이 풀리도록 }
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  StopWedget();
  Result := '';
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    StopWedget();
end;
