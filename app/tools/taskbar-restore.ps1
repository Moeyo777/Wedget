# 비상 복구: wedget이 강제 종료되어 작업표시줄이 숨은 채 남았을 때 다시 보이게 한다.
# 실행: Win+R → powershell -ExecutionPolicy Bypass -File "<이 파일 경로>"
# (그래도 안 보이면 작업 관리자에서 "Windows 탐색기"를 다시 시작하면 된다.)
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class TaskbarRestore {
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern IntPtr FindWindowExW(IntPtr p, IntPtr after, string cls, string title);
  [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr h, int cmd);
  public static int ShowAll() { int n = 0;
    foreach (var cls in new[] { "Shell_TrayWnd", "Shell_SecondaryTrayWnd" }) {
      IntPtr h = IntPtr.Zero;
      while ((h = FindWindowExW(IntPtr.Zero, h, cls, null)) != IntPtr.Zero) { ShowWindow(h, 8 /* SW_SHOWNA */); n++; }
    }
    return n; }
}
"@
"Restored {0} taskbar window(s)." -f [TaskbarRestore]::ShowAll()
# wedget은 실행 중 자동 숨김을 켜 둔다: 작업표시줄이 원래처럼 자리를 차지하도록 끈다.
& (Join-Path $PSScriptRoot "taskbar-autohide.ps1") off
