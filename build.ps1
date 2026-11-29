param(
    [ValidateSet('debug', 'release')]
    [string]$Profile = 'debug',

    [switch]$Installer,

    [string]$InnoCompiler
)

$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT') { throw 'This script builds the Windows x64 application.' }
if ($Installer) { $Profile = 'release' }

function Get-InnoCompiler {
    if ($InnoCompiler) { return (Resolve-Path -LiteralPath $InnoCompiler).Path }
    $command = Get-Command ISCC.exe -ErrorAction SilentlyContinue
    if ($command) { return $command.Source }

    $programs = [Environment]::GetEnvironmentVariable('ProgramFiles(x86)')
    foreach ($folder in @('Inno Setup 6', 'Inno Setup 7')) {
        $installed = Join-Path $programs "$folder/ISCC.exe"
        if (Test-Path -LiteralPath $installed -PathType Leaf) { return $installed }
    }

    $toolDir = Join-Path $PSScriptRoot 'work/inno-6.7.4'
    $compiler = Join-Path $toolDir 'ISCC.exe'
    if (Test-Path -LiteralPath $compiler -PathType Leaf) { return $compiler }

    $download = Join-Path $PSScriptRoot 'work/innosetup-6.7.4.exe'
    $null = New-Item -ItemType Directory -Force (Split-Path -Parent $download)
    $hash = 'a549929319f9120716677c685535ca4671e4b937b5fdc87e2585f32d8eb30e8c'
    if (-not (Test-Path -LiteralPath $download -PathType Leaf) -or
        (Get-FileHash -LiteralPath $download).Hash -ne $hash) {
        Write-Host 'Downloading the portable installer compiler...'
        Invoke-WebRequest -Uri 'https://github.com/jrsoftware/issrc/releases/download/is-6_7_4/innosetup-6.7.4.exe' -OutFile $download
    }
    if ((Get-FileHash -LiteralPath $download).Hash -ne $hash) {
        throw 'Inno Setup checksum does not match the official release.'
    }
    $toolArgs = @('/PORTABLE=1', '/CURRENTUSER', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/NOICONS', ('/DIR="{0}"' -f $toolDir))
    $process = Start-Process -FilePath $download -ArgumentList $toolArgs -Wait -PassThru -WindowStyle Hidden
    if ($process.ExitCode -or -not (Test-Path -LiteralPath $compiler -PathType Leaf)) {
        throw "Could not prepare the installer compiler (exit code $($process.ExitCode))."
    }
    return $compiler
}

Push-Location $PSScriptRoot
try {
    $metadataOutput = & cargo metadata --locked --no-deps --format-version 1
    if ($LASTEXITCODE) { throw 'Cargo could not read the project metadata.' }
    $metadata = $metadataOutput | ConvertFrom-Json
    $version = ($metadata.packages | Where-Object name -eq 'qalculite').version
    $target = 'x86_64-pc-windows-msvc'
    $buildArgs = @('build', '--locked', '--target', $target)

    $originalFlags = $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS
    try {
        if ($Profile -eq 'release') {
            $buildArgs += '--release'
            $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = ("$originalFlags -C target-feature=+crt-static").Trim()
        }
        & cargo @buildArgs
        if ($LASTEXITCODE) { throw "Cargo build failed (exit code $LASTEXITCODE)." }
    } finally {
        $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = $originalFlags
    }

    $appDir = Join-Path $metadata.target_directory "$target/$Profile"
    $engine = Join-Path $appDir 'engine'
    $archive = Join-Path $PSScriptRoot 'vendor/qalculate/windows-x64-5.9.0.zip'
    $bundleHash = (Get-FileHash -LiteralPath $archive).Hash
    $marker = Join-Path $engine '.bundle-sha256'
    if (-not (Test-Path -LiteralPath (Join-Path $engine 'qalc.exe') -PathType Leaf) -or
        -not (Test-Path -LiteralPath $marker -PathType Leaf) -or
        [IO.File]::ReadAllText($marker) -ne $bundleHash) {
        Expand-Archive -LiteralPath $archive -DestinationPath $engine -Force
        [IO.File]::WriteAllText($marker, $bundleHash)
    }
    Write-Host "Application: $(Join-Path $appDir 'qalculite.exe')"

    if ($Installer) {
        $compiler = Get-InnoCompiler
        $output = Join-Path $PSScriptRoot 'outputs'
        $null = New-Item -ItemType Directory -Force $output
        & $compiler /Qp "/DAppVersion=$version" "/DAppDir=$appDir" "/O$output" (Join-Path $PSScriptRoot 'packaging/windows/setup.iss')
        if ($LASTEXITCODE) { throw "Installer compilation failed (exit code $LASTEXITCODE)." }
        Write-Host "Installer: $(Join-Path $output "Qalculite-$version-windows-x64-setup.exe")"
    }
} finally {
    Pop-Location
}

