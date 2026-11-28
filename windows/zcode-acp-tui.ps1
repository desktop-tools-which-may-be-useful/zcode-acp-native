param(
  [Parameter(ValueFromRemainingArguments = $true)]
  [string[]]$Rest
)

$ErrorActionPreference = 'Stop'

$exeDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$native = Join-Path $exeDir 'zcode-acp-native.exe'
$martty = Join-Path $exeDir 'martty.exe'
$sessionRoot = Join-Path $env:USERPROFILE '.zcode\martty\sessions'

if (-not (Test-Path $native)) { throw "missing $native" }

if ($Rest.Count -gt 0 -and $Rest[0] -eq 'login') {
  & $native login @($Rest[1..($Rest.Count - 1)])
  exit $LASTEXITCODE
}

if ($Rest.Count -gt 0 -and $Rest[0] -eq '--acp') {
  $argsOut = @($Rest[1..($Rest.Count - 1)])
  $resume = $env:ZCODE_ACP_TUI_RESUME_SESSION
  if (-not $resume) {
    & $native @argsOut
    exit $LASTEXITCODE
  }
  $input | ForEach-Object {
    $line = $_
    if ($line -match '"method"\s*:\s*"session/(new|resume)"') {
      $line = $line -replace '"method"\s*:\s*"session/(new|resume)"', '"method":"session/resume"'
      if ($line -match '"sessionId"') {
        $line = $line -replace '"sessionId"\s*:\s*"[^"]*"', ('"sessionId":"{0}"' -f $resume)
      } else {
        $line = $line -replace '"params"\s*:\s*\{', ('"params":{{"sessionId":"{0}",' -f $resume)
      }
    }
    $line
  } | & $native @argsOut
  exit $LASTEXITCODE
}

if (-not (Test-Path $martty)) { throw "missing $martty; install Martty Windows binary first" }
New-Item -ItemType Directory -Force $sessionRoot | Out-Null

if ($Rest.Count -ge 2 -and $Rest[0] -eq '--resume') {
  $env:ZCODE_ACP_TUI_RESUME_SESSION = $Rest[1]
  $tuiArgs = @('--agent', 'zcode-acp-tui', '--agent-arg', '--acp', '--session-root', $sessionRoot)
  if ($Rest.Count -gt 2) { $tuiArgs += $Rest[2..($Rest.Count - 1)] }
  & $martty @tuiArgs
  exit $LASTEXITCODE
}

$env:ZCODE_ACP_TUI_RESUME_SESSION = $null
$tuiArgs = @('--agent', 'zcode-acp-tui', '--agent-arg', '--acp', '--session-root', $sessionRoot)
if ($Rest.Count -gt 0) { $tuiArgs += $Rest }
& $martty @tuiArgs
exit $LASTEXITCODE
