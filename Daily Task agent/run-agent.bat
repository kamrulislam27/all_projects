@echo off
setlocal EnableDelayedExpansion
title Daily Login Agent - Agent Router
cd /d "%~dp0"

echo ============================================================
echo   Daily Login Agent - Agent Router
echo   Click once = login now + keep daily scheduler running.
echo   Close this window to stop the scheduler.
echo ============================================================
echo.

REM ---- 1) Check Node.js -------------------------------------------------------
where node >nul 2>&1
if errorlevel 1 (
    echo [ERROR] Node.js not found. Install it from https://nodejs.org
    echo         then run this file again.
    pause
    exit /b 1
)

REM ---- 2) Install dependencies if missing -------------------------------------
if not exist "node_modules" (
    echo [SETUP] Installing dependencies (first run only)...
    call npm install
    if errorlevel 1 (
        echo [ERROR] npm install failed. Check your internet connection.
        pause
        exit /b 1
    )
)

REM ---- 3) Check .env exists ---------------------------------------------------
if not exist ".env" (
    echo [ERROR] .env file is missing. Create it with your credentials.
    pause
    exit /b 1
)

echo.
echo ************************************************************
echo  [1/2] Logging in now (this opens Brave)...
echo ************************************************************
call npm run now
if errorlevel 1 (
    echo [WARN] Immediate login did not complete. The scheduler
    echo        will retry at the scheduled time.
)

echo.
echo ************************************************************
echo  [2/2] Starting daily scheduler...
echo  Runs at the time set by LOGIN_CRON in .env (default 09:00).
echo  Keep this window open - closing it stops the scheduler.
echo ************************************************************
echo.
call npm start

echo.
echo [DONE] The agent has exited.
pause