param(
    [string]$RepositoryUrl = '',
    [string]$Message = 'Update NovaBot'
)

$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot

function Invoke-Git {
    & git @args
    if ($LASTEXITCODE -ne 0) { throw "Git failed. Resolve the error above and run the upload again." }
}

try {
    if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
        throw 'Install Git from https://git-scm.com/downloads first.'
    }
    if (-not (Test-Path -LiteralPath '.git')) { Invoke-Git init -b main }
    $repoRoot = (& git rev-parse --show-toplevel)
    if ($LASTEXITCODE -ne 0 -or [IO.Path]::GetFullPath($repoRoot) -ne [IO.Path]::GetFullPath($PSScriptRoot)) {
        throw 'Run this script from its own NovaBot Git repository.'
    }
    $remotes = @(Invoke-Git remote)
    $origin = ''
    if ($remotes -contains 'origin') { $origin = (Invoke-Git remote get-url origin) }
    if (-not $RepositoryUrl) { $RepositoryUrl = $origin }
    if (-not $RepositoryUrl) { $RepositoryUrl = 'https://github.com/sootypage/novabot' }
    if ($RepositoryUrl -notmatch '^(https://github\.com/|git@github\.com:)[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+/?$') {
        throw 'Use a GitHub HTTPS or SSH repository URL, without a token in the URL.'
    }
    if ($origin -and $origin -ne $RepositoryUrl) {
        throw 'The origin remote points somewhere else. Check git remote -v before uploading.'
    }
    foreach ($key in @('user.name', 'user.email')) {
        $value = (& git config --get $key)
        if ($LASTEXITCODE -ne 0 -or -not $value) {
            throw 'Set your Git identity first: git config --global user.name "Your Name" and git config --global user.email "you@example.com"'
        }
    }
    $branch = (Invoke-Git branch --show-current)
    if (-not $branch) { throw 'Check out a branch before uploading (the repository has a detached HEAD).' }
    $ignoredTracked = @(Invoke-Git ls-files -ci --exclude-standard)
    if ($ignoredTracked.Count -gt 0) {
        throw 'Some ignored files are already tracked. Run git ls-files -ci --exclude-standard and untrack those files before uploading.'
    }
    # Preserve reference pictures stored inside Cargo's ignored build directory.
    if (-not (Test-Path -LiteralPath 'scam_images')) {
        foreach ($imageFolder in @('target/debug/scam_images', 'target/release/scam_images')) {
            if (Test-Path -LiteralPath $imageFolder -PathType Container) {
                Copy-Item -LiteralPath $imageFolder -Destination 'scam_images' -Recurse
                Write-Host 'Copied reference pictures to scam_images so Git can upload them.'
                break
            }
        }
    }
    if (-not $origin) { Invoke-Git remote add origin $RepositoryUrl }
    Invoke-Git add --all
    & git diff --cached --quiet
    $diffResult = $LASTEXITCODE
    if ($diffResult -eq 1) { Invoke-Git commit -m $Message }
    elseif ($diffResult -ne 0) { throw 'Could not inspect staged changes.' }
    Invoke-Git push --set-upstream origin $branch
    Write-Host 'NovaBot uploaded. Secrets, build output and runtime data are excluded by .gitignore.'
} catch {
    Write-Error $_ -ErrorAction Continue
    exit 1
}
