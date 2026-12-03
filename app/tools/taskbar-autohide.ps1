param([ValidateSet("status", "on", "off")][string]$Mode = "status")
# Windows 작업표시줄 "자동 숨기기"를 공식 API(SHAppBarMessage ABM_GETSTATE/ABM_SETSTATE)로 확인·켜기·끄기.
# 설정 앱의 "작업 표시줄 자동 숨기기"와 같은 설정이라 언제든 되돌릴 수 있다. 관리자 권한 필요 없음.
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class Taskbar {
  [StructLayout(LayoutKind.Sequential)] public struct APPBARDATA { public int cbSize; public IntPtr hWnd; public uint uCallbackMessage; public uint uEdge; public int left, top, right, bottom; public IntPtr lParam; }
  [DllImport("shell32.dll")] static extern UIntPtr SHAppBarMessage(uint msg, ref APPBARDATA d);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern IntPtr FindWindowW(string c, string t);
  const uint ABM_GETSTATE = 4, ABM_SETSTATE = 10; const int ABS_AUTOHIDE = 1;
  static APPBARDATA Data() { var d = new APPBARDATA(); d.cbSize = Marshal.SizeOf(d); d.hWnd = FindWindowW("Shell_TrayWnd", null); return d; }
  public static bool AutoHide() { var d = Data(); return ((long)SHAppBarMessage(ABM_GETSTATE, ref d) & ABS_AUTOHIDE) != 0; }
  public static void Set(bool on) { var d = Data(); d.lParam = (IntPtr)(on ? ABS_AUTOHIDE : 0); SHAppBarMessage(ABM_SETSTATE, ref d); }
}
"@
if ($Mode -eq "on") { [Taskbar]::Set($true) } elseif ($Mode -eq "off") { [Taskbar]::Set($false) }
Start-Sleep -Milliseconds 500
"autohide=" + [Taskbar]::AutoHide()
