<#
.SYNOPSIS
    Counts how many of the declarations in imgui.h the crate implements.

.DESCRIPTION
    Reads every `IMGUI_API` declaration inside `namespace ImGui`, turns each name into the
    snake_case spelling the crate would use, and checks whether that function exists as a `pub fn`
    anywhere under `rust/crates/oxidized-imgui/src`.

    The conversion is the interesting part. Inserting an underscore before every capital that
    follows a lower case letter is right for `BeginChild` and wrong for an acronym run: it turns
    `ColorConvertRGBtoHSV` into `color_convert_rg_bto_hsv`, with the separator in the middle of the
    acronym, while the spelling anyone would write is `color_convert_rgb_to_hsv`. Those cases are
    listed in `$AcronymSpellings` instead of being bent out of shape in the code.

    Exit code is 1 when something is missing, so this can gate a build.

.PARAMETER Root
    Repository root. Defaults to the two levels above this script.

.PARAMETER ListMissing
    Prints every missing declaration, not only the count.
#>
param(
    [string] $Root = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path,
    [switch] $ListMissing
)

$ErrorActionPreference = 'Stop'

function Convert-ToSnakeCase {
    param([string] $Name)
    $builder = [System.Text.StringBuilder]::new()
    for ($i = 0; $i -lt $Name.Length; $i++) {
        $current = $Name[$i]
        if ([char]::IsUpper($current)) {
            if ($i -gt 0) {
                $previous = $Name[$i - 1]
                $next = if ($i + 1 -lt $Name.Length) { $Name[$i + 1] } else { [char]0 }
                $startsWord = [char]::IsLower($previous) -or [char]::IsDigit($previous)
                $endsAcronym = [char]::IsUpper($previous) -and [char]::IsLower($next)
                if ($startsWord -or $endsAcronym) {
                    [void] $builder.Append('_')
                }
            }
            [void] $builder.Append([char]::ToLowerInvariant($current))
        }
        else {
            [void] $builder.Append($current)
        }
    }
    return $builder.ToString()
}

# The reference spells these acronym runs without a separator, and no mechanical conversion
# recovers that, so they are written down.
$AcronymSpellings = @{
    'ColorConvertRGBtoHSV' = 'color_convert_rgb_to_hsv'
    'ColorConvertHSVtoRGB' = 'color_convert_hsv_to_rgb'
}

$headerPath = Join-Path $Root 'imgui.h'
$sourcePath = Join-Path $Root 'rust/crates/oxidized-imgui/src'
if (-not (Test-Path $headerPath)) { throw "imgui.h not found at $headerPath" }
if (-not (Test-Path $sourcePath)) { throw "source not found at $sourcePath" }

$implemented = @{}
foreach ($file in Get-ChildItem $sourcePath -Recurse -Filter *.rs) {
    $text = Get-Content $file.FullName -Raw
    foreach ($match in [regex]::Matches($text, 'pub fn ([a-z0-9_]+)')) {
        $implemented[$match.Groups[1].Value] = $true
    }
}

$declared = [ordered]@{}
$insideNamespace = $false
$header = Get-Content $headerPath
foreach ($line in $header) {
    if ($line -match '^namespace ImGui\s*$') { $insideNamespace = $true; continue }
    if ($insideNamespace -and $line -match '^\}\s*//\s*namespace ImGui') { break }
    if (-not $insideNamespace) { continue }
    if ($line -notmatch 'IMGUI_API') { continue }
    $withoutComment = $line -replace '//.*$', ''
    if ($withoutComment -match '([A-Za-z_][A-Za-z0-9_]*)\s*\(') {
        $declared[$matches[1]] = $true
    }
}

$missing = [System.Collections.Generic.List[string]]::new()
foreach ($name in $declared.Keys) {
    $snake = if ($AcronymSpellings.ContainsKey($name)) {
        $AcronymSpellings[$name]
    }
    else {
        Convert-ToSnakeCase $name
    }
    if (-not $implemented.ContainsKey($snake)) {
        $missing.Add($name)
    }
}

$total = $declared.Count
$present = $total - $missing.Count
$percent = if ($total -eq 0) { 0 } else { [math]::Round(100.0 * $present / $total, 1) }

Write-Output "declared in imgui.h : $total"
Write-Output "present in the crate: $present"
Write-Output "missing             : $($missing.Count)"
Write-Output "coverage            : $percent percent"

if ($ListMissing) {
    foreach ($name in ($missing | Sort-Object)) {
        Write-Output "  $name -> $(Convert-ToSnakeCase $name)"
    }
}

if ($missing.Count -gt 0) { exit 1 }
exit 0
