# Packs Zcenery Studio for the Microsoft Store: target/studio/zcenery-studio_<version>_x64.msix.
#   powershell -ExecutionPolicy Bypass -File apps/studio/msix/build-msix.ps1
# Needs Rust (MSVC) and the Windows SDK. The Store signs the package, so it is unsigned here.
$ErrorActionPreference = 'Stop'

$Repo = Resolve-Path "$PSScriptRoot/../../.."
$Layout = "$Repo/target/msix"
$Icon = "$Repo/crates/lc-ui/assets/png/icon-256.png"

function Invoke-Tool([string]$Program, [string[]]$Arguments) {
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Program failed ($LASTEXITCODE)" }
}

function Find-SdkTool([string]$Name) {
    $kits = "${env:ProgramFiles(x86)}/Windows Kits/10/bin/10.*/x64/$Name"
    $newest = Get-ChildItem $kits | Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
    if (-not $newest) { throw "$Name not found: install the Windows SDK" }
    $newest.FullName
}

# The Store takes no version that starts with 0 and keeps the fourth number for itself, so
# Studio 0.2.4 is 1.2.4.0 there, and Studio 1.0.0 will be 2.0.0.0.
function Get-StoreVersion([string]$StudioVersion) {
    $major, $minor, $patch = $StudioVersion.Split('.') | ForEach-Object { [int]$_ }
    "$($major + 1).$minor.$patch.0"
}

function Save-Icon([string]$Name, [int]$Size) {
    $source = [System.Drawing.Image]::FromFile($Icon)
    $scaled = New-Object System.Drawing.Bitmap $Size, $Size
    $canvas = [System.Drawing.Graphics]::FromImage($scaled)
    $canvas.InterpolationMode = 'HighQualityBicubic'
    $canvas.PixelOffsetMode = 'HighQuality'
    $canvas.DrawImage($source, 0, 0, $Size, $Size)
    $scaled.Save("$Layout/Images/$Name.png", [System.Drawing.Imaging.ImageFormat]::Png)
    $canvas.Dispose(); $scaled.Dispose(); $source.Dispose()
}

# Windows picks the picture that fits the screen's scale; "unplated" has no square behind it.
function Save-Icons {
    Add-Type -AssemblyName System.Drawing
    New-Item -ItemType Directory -Force "$Layout/Images" | Out-Null
    foreach ($scale in 100, 125, 150) {
        Save-Icon "StoreLogo.scale-$scale" ([math]::Ceiling(50 * $scale / 100))
        Save-Icon "Square44x44Logo.scale-$scale" (44 * $scale / 100)
        Save-Icon "Square150x150Logo.scale-$scale" ([math]::Ceiling(150 * $scale / 100))
    }
    foreach ($size in 16, 24, 32, 48, 256) {
        Save-Icon "Square44x44Logo.targetsize-$size" $size
        Save-Icon "Square44x44Logo.targetsize-${size}_altform-unplated" $size
    }
}

# One index with every picture: makepri's standard setup puts the 125 and 150 % pictures in
# separate indexes, meant for separate packages that we don't make.
function Save-IndexConfig([string]$Path) {
    Invoke-Tool (Find-SdkTool 'makepri.exe') @('createconfig', '/o', '/cf', $Path, '/dq', 'en-US')
    $config = New-Object System.Xml.XmlDocument
    $config.Load($Path)
    $packaging = $config.DocumentElement.SelectSingleNode('packaging')
    if ($packaging) { $config.DocumentElement.RemoveChild($packaging) | Out-Null }
    $config.Save($Path)
}

function Save-Layout([string]$StudioVersion) {
    if (Test-Path $Layout) { Remove-Item -Recurse -Force $Layout }
    New-Item -ItemType Directory $Layout | Out-Null
    Copy-Item "$Repo/target/release/zcenery-studio.exe", "$Repo/target/release/zcenery.exe" $Layout
    Save-Icons
    # The picture index is made before the manifest is there: it must not list the manifest.
    $config = "$Repo/target/msix-priconfig.xml"
    Save-IndexConfig $config
    Invoke-Tool (Find-SdkTool 'makepri.exe') @('new', '/o', '/pr', $Layout, '/cf', $config, '/in', 'Zcenery.ZceneryStudio', '/of', "$Layout/resources.pri")
    $manifest = Get-Content -Raw -Encoding UTF8 "$PSScriptRoot/AppxManifest.xml"
    $manifest = $manifest.Replace('@VERSION@', (Get-StoreVersion $StudioVersion))
    [System.IO.File]::WriteAllText("$Layout/AppxManifest.xml", $manifest)
}

Push-Location $Repo
try {
    Invoke-Tool 'cargo' @('build', '--release', '--locked', '-p', 'lc-studio', '-p', 'lc-app')
    $version = (Select-String -Path 'Cargo.toml' -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
    Save-Layout $version
    New-Item -ItemType Directory -Force 'target/studio' | Out-Null
    $package = "$Repo/target/studio/zcenery-studio_${version}_x64.msix"
    Invoke-Tool (Find-SdkTool 'makeappx.exe') @('pack', '/o', '/d', $Layout, '/p', $package)
    Write-Host "Made $package"
} finally {
    Pop-Location
}
