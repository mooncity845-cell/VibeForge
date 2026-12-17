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
        $hasher = [Security.Cryptography.SHA256]::Create()
        $inputStream = [IO.File]::OpenRead($file)
        try {
            $actual = [BitConverter]::ToString($hasher.ComputeHash($inputStream)).Replace('-', '')
        } finally {
            $inputStream.Dispose()
            $hasher.Dispose()
        }
        if ($actual -ne $hash) { throw ('SHA-256 mismatch ' + [IO.Path]::GetFileName($file)) }
    }
    $zip = Join-Path $stage 'whisper.zip'
    $model = Join-Path $stage 'ggml-tiny.bin'
    Save-VerifiedFile 'https://github.com/ggml-org/whisper.cpp/releases/download/v1.8.2/whisper-bin-x64.zip' $zip 'b1514ebc099765e39fa37eb780b92a140a94c86bb0b3b3d98226b38825979732'
    Save-VerifiedFile 'https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.bin?download=true' $model 'be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21'
    [void][Reflection.Assembly]::Load('System.IO.Compression.FileSystem, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089')
    $files = Join-Path $stage 'files'
    [IO.Compression.ZipFile]::ExtractToDirectory($zip, $files)
    $found = [IO.Directory]::GetFiles($files,'whisper-cli.exe',[IO.SearchOption]::AllDirectories)
    if ($found.Length -eq 0) { throw 'CLI missing' }
    $cliPath = $found[0]
    $ready = Join-Path $stage 'ready'
    [void][IO.Directory]::CreateDirectory($ready)
    [IO.File]::Copy($cliPath,(Join-Path $ready 'whisper-cli.exe'))
    foreach ($dll in [IO.Directory]::GetFiles([IO.Path]::GetDirectoryName($cliPath),'*.dll')) {
        [IO.File]::Copy($dll,(Join-Path $ready ([IO.Path]::GetFileName($dll))))
    }
    [IO.File]::Move($model,(Join-Path $ready 'ggml-tiny.bin'))
    [IO.Directory]::Move($ready,(Join-Path (Get-Location) 'voice-182'))
} finally {
    [IO.Directory]::Delete($stage,$true)
}
