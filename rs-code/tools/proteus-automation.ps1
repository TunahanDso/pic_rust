# Explicit, local Windows automation. Never parses or patches a native Proteus file.
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes,System.Windows.Forms
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class RsWindow {
 [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
 [DllImport("user32.dll")] public static extern bool IsWindowEnabled(IntPtr h);
 [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
 [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h,int n);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
}
'@
function Normal-Path([string]$path) {
 if ($path.StartsWith('\\?\UNC\',[StringComparison]::OrdinalIgnoreCase)) { $path='\\'+$path.Substring(8) }
 elseif ($path.StartsWith('\\?\')) { $path=$path.Substring(4) }
 return [IO.Path]::GetFullPath($path)
}
function Find-Target {
 $p = @(Get-Process -Name PDS -ErrorAction SilentlyContinue | Where-Object {
  $_.MainWindowHandle -ne 0 -and $_.MainWindowTitle -ceq $env:RS_TITLE -and
  $_.Path -and (Normal-Path $_.Path).Equals((Normal-Path $env:RS_EXE),[StringComparison]::OrdinalIgnoreCase)
 })
 if ($p.Count -ne 1) { throw 'Exactly one matching PDS.exe path and exact window title required.' }
 return $p[0]
}
function Foreground-Main($p) {
 $p.Refresh()
 $h = $p.MainWindowHandle
 if ($h -eq [IntPtr]::Zero -or -not [RsWindow]::IsWindowEnabled($h)) { throw 'Main window disabled or modal dialog open.' }
 if ([RsWindow]::IsIconic($h)) { [void][RsWindow]::ShowWindow($h,9) }
 [void][RsWindow]::SetForegroundWindow($h)
 Start-Sleep -Milliseconds 150
 if ([RsWindow]::GetForegroundWindow() -ne $h) { throw 'Cannot verify foreground Proteus window; no shortcut dispatched.' }
}
function Dialog-Root($p) {
 $root = [Windows.Automation.AutomationElement]::RootElement
 $pc = New-Object Windows.Automation.PropertyCondition([Windows.Automation.AutomationElement]::ProcessIdProperty,[int]$p.Id)
 $all = $root.FindAll([Windows.Automation.TreeScope]::Children,$pc)
 $matches = @($all | Where-Object { $_.Current.Name -ceq $env:RS_DIALOG -and $_.Current.NativeWindowHandle -ne 0 -and $_.Current.NativeWindowHandle -ne $p.MainWindowHandle.ToInt64() })
 if ($matches.Count -ne 1) { throw 'Exactly one matching component dialog required; open it manually first.' }
 return $matches[0]
}
function Find-Field($dialog,$id) {
 if ([string]::IsNullOrWhiteSpace($id)) { throw 'Enter an inspected field AutomationId.' }
 $cond = New-Object Windows.Automation.PropertyCondition([Windows.Automation.AutomationElement]::AutomationIdProperty,$id)
 $all = @($dialog.FindAll([Windows.Automation.TreeScope]::Descendants,$cond))
 if ($all.Count -ne 1) { throw 'Field AutomationId missing or ambiguous.' }
 $el=$all[0]
 if (-not $el.Current.IsEnabled) { throw 'Field disabled.' }
 $pattern=$null
 if (-not $el.TryGetCurrentPattern([Windows.Automation.ValuePattern]::Pattern,[ref]$pattern)) { throw 'Field does not expose UI Automation ValuePattern.' }
 if ($pattern.Current.IsReadOnly) { throw 'Field read only.' }
 return $pattern
}
try {
 if ($env:RS_OP -eq 'list') {
  Get-Process -Name PDS -ErrorAction SilentlyContinue | Where-Object {$_.MainWindowHandle -ne 0} | ForEach-Object { Write-Output ("PID {0} | TITLE {1} | EXE {2}" -f $_.Id,$_.MainWindowTitle,$_.Path) }
  exit 0
 }
 $p=Find-Target
 if ($env:RS_OP -eq 'inspect' -or $env:RS_OP -eq 'edit') {
  $dialog=Dialog-Root $p
  if ($env:RS_OP -eq 'inspect') {
   $all=$dialog.FindAll([Windows.Automation.TreeScope]::Descendants,[Windows.Automation.Condition]::TrueCondition)
   foreach($el in $all) {
    $vp=$null
    if ($el.TryGetCurrentPattern([Windows.Automation.ValuePattern]::Pattern,[ref]$vp)) {
     Write-Output ("FIELD | Name={0} | Id={1} | ReadOnly={2} | Value={3}" -f $el.Current.Name,$el.Current.AutomationId,$vp.Current.IsReadOnly,$vp.Current.Value)
    }
   }
   exit 0
  }
  $hex=Normal-Path $env:RS_HEX
  if (-not [IO.File]::Exists($hex) -or [IO.Path]::GetExtension($hex) -ine '.hex') {throw 'HEX unavailable.'}
  $program=Find-Field $dialog $env:RS_FIELD
  $clock=$null
  if ($env:RS_CLOCK_ID) {
   if ($env:RS_CLOCK_ID -ceq $env:RS_FIELD) {throw 'Clock and program fields must differ.'}
   $clock=Find-Field $dialog $env:RS_CLOCK_ID
  }
  $old=$program.Current.Value
  $oldClock=if($clock){$clock.Current.Value}else{''}
  try {
   $program.SetValue($hex)
   if ($program.Current.Value -cne $hex) {throw 'Program field readback differs.'}
   if ($clock) {$clock.SetValue($env:RS_CLOCK);if($clock.Current.Value -cne $env:RS_CLOCK){throw 'Clock field readback differs.'}}
  } catch {
   try {$program.SetValue($old);if($clock){$clock.SetValue($oldClock)}} catch {}
   throw
  }
  Write-Output 'FIELDS_UPDATED_AND_READ_BACK: review the open component dialog and accept it in Proteus. No project save was performed.'
  exit 0
 }
 $keys=switch($env:RS_OP){'run'{'{F12}'} 'pause'{'{BREAK}'} 'stop'{'+{BREAK}'} 'save'{'^s'} default{throw 'Unsupported command.'}}
 Foreground-Main $p
 [System.Windows.Forms.SendKeys]::SendWait($keys)
 Write-Output ("SHORTCUT_DISPATCHED: "+$env:RS_OP+"; inspect Proteus to establish actual result.")
} catch { [Console]::Error.WriteLine($_.Exception.Message);exit 1 }
