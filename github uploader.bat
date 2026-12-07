@echo off
setlocal enableextensions
set "repository=https://github.com/sootypage/novabot.git"

where git >nul 2>&1
if errorlevel 1 (
    echo Git was not found. Install Git for Windows and reopen your terminal. 1>&2
    exit /b 1
)

pushd "%~dp0" || exit /b 1
if not exist Cargo.toml goto wrong_folder
if not exist src\main.rs goto wrong_folder

if not exist .git (
    git init -b main || goto failed
)
set "branch="
for /f "delims=" %%I in ('git symbolic-ref --quiet HEAD') do set "branch=%%I"
if not "%branch%"=="refs/heads/main" (
    echo Switch to the local main branch before running the uploader. 1>&2
    goto failed
)

git fetch --no-tags "%repository%" refs/heads/main || goto failed
git rev-parse --verify HEAD >nul 2>&1
if errorlevel 1 (
    rem Use GitHub's history as the starting point without replacing local files.
    git reset --mixed FETCH_HEAD || goto failed
)
git merge-base --is-ancestor FETCH_HEAD HEAD
if errorlevel 1 (
    echo GitHub has changes missing from your local main branch. Integrate them before uploading. 1>&2
    goto failed
)

set project_paths=.gitattributes src scam_images Cargo.toml Cargo.lock README.md env.example start.bat start.sh "github uploader.bat"
set private_paths=":(exclude,glob,icase)**/.env*" ":(exclude,glob,icase)**/target/**"
git diff --cached --quiet -- . ":(exclude).gitattributes" ":(exclude)src" ":(exclude)scam_images" ":(exclude)Cargo.toml" ":(exclude)Cargo.lock" ":(exclude)README.md" ":(exclude)env.example" ":(exclude)start.bat" ":(exclude)start.sh" ":(exclude)github uploader.bat"
if errorlevel 1 goto unexpected_staging
git diff --cached --quiet -- ":(glob,icase)**/.env*" ":(glob,icase)**/target/**"
if errorlevel 1 goto unexpected_staging

rem Skip deletions so a source download can upload without deleting remote files.
git add --ignore-removal -- %project_paths% %private_paths% || goto failed
git update-index --chmod=+x -- start.sh || goto failed

git diff --cached --quiet
if errorlevel 1 goto review
git merge-base --is-ancestor HEAD FETCH_HEAD
if errorlevel 1 goto review
echo Nothing to upload.
goto done

:review
echo.
echo Upload to %repository% ^(main^)
echo.
git --no-pager log --oneline FETCH_HEAD..HEAD || goto failed
git --no-pager diff --cached --name-status || goto failed
choice /c YN /n /m "Commit and push these changes? [Y/N] "
if errorlevel 2 goto cancelled
if not errorlevel 1 goto cancelled

git diff --cached --quiet
if errorlevel 1 (
    git commit -m "Update NovaBot" || goto failed
)
git push "%repository%" HEAD:refs/heads/main || goto failed
echo Upload complete.
goto done

:cancelled
echo Upload cancelled. Any staged files are ready for review in Git.
goto done

:wrong_folder
echo Run this script from the NovaBot project folder. 1>&2
goto failed

:unexpected_staging
echo The index includes files outside the uploader's project paths. Review git status and unstage those files first. 1>&2

:failed
echo Upload failed. See the message above. 1>&2
popd
exit /b 1

:done
popd
exit /b 0
