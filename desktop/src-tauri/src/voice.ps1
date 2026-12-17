# Called only by the explicit download button. Verify both files before extraction.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$stage = Join-Path (Get-Location) ([guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $stage | Out-Null
try {
    function Save-VerifiedFile($url,$file,$hash) {
        $curl = Join-Path $env:SystemRoot 'System32\curl.exe'
        if ($url.StartsWith('https://huggingface.co/')) { $url += '&vf=' + [guid]::NewGuid().ToString() }
        & $curl --disable --fail --silent --show-error --location --proto '=https' --proto-redir '=https' --retry 2 --connect-timeout 20 --max-time 180 --output $file $url
        if ($LASTEXITCODE -ne 0) { throw ('Download error ' + $LASTEXITCODE + ' ' + [IO.Path]::GetFileName($file)) }
        if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $hash) { throw ('SHA-256 mismatch ' + [IO.Path]::GetFileName($file)) }
    }
    $zip = Join-Path $stage 'whisper.zip'
    $model = Join-Path $stage 'ggml-tiny.bin'
    Save-VerifiedFile 'https://github.com/ggml-org/whisper.cpp/releases/download/v1.8.2/whisper-bin-x64.zip' $zip 'b1514ebc099765e39fa37eb780b92a140a94c86bb0b3b3d98226b38825979732'
    Save-VerifiedFile 'https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.bin?download=true' $model 'be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21'
    Expand-Archive -LiteralPath $zip -DestinationPath (Join-Path $stage 'files')
    $cli = Get-ChildItem -LiteralPath $stage -Recurse -Filter 'whisper-cli.exe' | Select-Object -First 1
    if (!$cli) { throw 'CLI missing' }
    $ready = Join-Path $stage 'ready'
    New-Item -ItemType Directory -Path $ready | Out-Null
    Copy-Item -LiteralPath $cli.FullName -Destination $ready
    Get-ChildItem -LiteralPath $cli.DirectoryName -Filter '*.dll' | Copy-Item -Destination $ready
    Move-Item -LiteralPath $model -Destination $ready
    if (Test-Path -LiteralPath 'voice-182') {throw 'Already installed'}
    Move-Item -LiteralPath $ready -Destination 'voice-182'
} finally {
    Remove-Item -LiteralPath $stage -Recurse -Force
}
