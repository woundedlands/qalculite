param(
    [Parameter(Mandatory)]
    [string]$UpstreamArchive
)

$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$expectedHash = '0e2e187c45f149edf05fd76d81af65b28be71a17304945824a43a8adcf2b3d20'
if ((Get-FileHash -LiteralPath $UpstreamArchive).Hash -ne $expectedHash) {
    throw 'Use the official Qalculate 5.9.0 Windows x64 portable archive.'
}
$UpstreamArchive = (Resolve-Path -LiteralPath $UpstreamArchive).Path
$vswhere = Join-Path ([Environment]::GetEnvironmentVariable('ProgramFiles(x86)')) 'Microsoft Visual Studio/Installer/vswhere.exe'
$installation = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
$dumpbin = Get-ChildItem "$installation/VC/Tools/MSVC/*/bin/Hostx64/x64/dumpbin.exe" |
    Sort-Object FullName -Descending |
    Select-Object -First 1 -ExpandProperty FullName
if (-not $dumpbin) { throw 'Install the MSVC C++ Build Tools to inspect DLL imports.' }

$scratch = Join-Path $repo "work/vendor-engine-$PID"
$unpacked = Join-Path $scratch 'upstream'
$payload = Join-Path $scratch 'payload'
$null = New-Item -ItemType Directory -Force $unpacked, $payload
try {
    Expand-Archive -LiteralPath $UpstreamArchive -DestinationPath $unpacked
    $source = Join-Path $unpacked 'qalculate'
    $queue = [Collections.Generic.Queue[string]]::new()
    $seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
    $queue.Enqueue('qalc.exe')
    $queue.Enqueue('gnuplot.exe')
    while ($queue.Count -gt 0) {
        $name = $queue.Dequeue()
        if (-not $seen.Add($name)) { continue }
        $file = Join-Path $source $name
        Copy-Item -LiteralPath $file -Destination $payload
        $imports = & $dumpbin /nologo /dependents $file
        if ($LASTEXITCODE) { throw "Could not inspect imports for $name." }
        foreach ($line in $imports) {
            if ($line -notmatch '^\s+([^\s\\/:]+\.dll)\s*$') { continue }
            $dependency = $Matches[1]
            if (Test-Path -LiteralPath (Join-Path $source $dependency) -PathType Leaf) {
                $queue.Enqueue($dependency)
            } elseif ($dependency -notmatch '^(api|ext)-ms-win-' -and
                -not (Test-Path -LiteralPath (Join-Path "$env:SystemRoot/System32" $dependency) -PathType Leaf)) {
                throw "$name imports $dependency, which is missing from the archive and Windows."
            }
        }
    }
    foreach ($entry in @('definitions', 'licenses', 'AUTHORS', 'COPYING')) {
        Copy-Item -LiteralPath (Join-Path $source $entry) -Destination $payload -Recurse
    }

    $originalPath = $env:PATH
    try {
        $env:PATH = Join-Path $env:SystemRoot 'System32'
        $qalc = Join-Path $payload 'qalc.exe'
        $result = '60 mph to km/h' | & $qalc -defaults -s 'unicode off' -s 'ignore locale 1' -f -
        if ($LASTEXITCODE -or -not ($result -match '96\.56064 km/h')) {
            throw 'The selected engine files could not calculate a unit conversion on a Windows-only PATH.'
        }
    } finally {
        $env:PATH = $originalPath
    }

    $vendor = Join-Path $repo 'vendor/qalculate'
    $null = New-Item -ItemType Directory -Force $vendor
    $archive = Join-Path $vendor 'windows-x64-5.9.0.zip'
    Compress-Archive -Path (Join-Path $payload '*') -DestinationPath $archive -Force -CompressionLevel Optimal
    Get-FileHash -LiteralPath $archive
} finally {
    $resolved = (Resolve-Path -LiteralPath $scratch).Path
    $work = (Resolve-Path -LiteralPath (Join-Path $repo 'work')).Path + [IO.Path]::DirectorySeparatorChar
    if ($resolved.StartsWith($work, [StringComparison]::OrdinalIgnoreCase)) {
        Remove-Item -LiteralPath $resolved -Recurse -Force
    }
}

