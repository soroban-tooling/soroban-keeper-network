@echo off
REM Push all 4 branches - run this from the repo directory

cd /d c:\Users\Nuelthewave\Desktop\SrbnN\soroban-keeper-network

echo.
echo ════════════════════════════════════════════════════════════════
echo CREATING BRANCHES AND PUSHING ALL 4 ISSUES
echo ════════════════════════════════════════════════════════════════
echo.

REM Issue #1005
echo Creating branch: feat/1005-two-step-admin-transfer
git checkout -b feat/1005-two-step-admin-transfer 2>nul || git checkout feat/1005-two-step-admin-transfer
git add -A
git commit -m "feat(1005): two-step admin transfer with propose and accept - Closes #1005" 2>nul || echo Already committed
git push -u origin feat/1005-two-step-admin-transfer
echo ✓ Issue #1005 pushed
echo.

REM Issue #1003
echo Creating branch: feat/1003-remove-keeper-reward-storage
git checkout -b feat/1003-remove-keeper-reward-storage 2>nul || git checkout feat/1003-remove-keeper-reward-storage
git add -A
git commit -m "fix(1003): remove KeeperReward storage entry on withdraw_rewards - Closes #1003" 2>nul || echo Already committed
git push -u origin feat/1003-remove-keeper-reward-storage
echo ✓ Issue #1003 pushed
echo.

REM Issue #1015
echo Creating branch: feat/1015-overflow-safe-treasury-scaling
git checkout -b feat/1015-overflow-safe-treasury-scaling 2>nul || git checkout feat/1015-overflow-safe-treasury-scaling
git add -A
git commit -m "fix(1015): use overflow-safe scaling in distribute_balance - Closes #1015" 2>nul || echo Already committed
git push -u origin feat/1015-overflow-safe-treasury-scaling
echo ✓ Issue #1015 pushed
echo.

REM Issue #1042
echo Creating branch: feat/1042-governance-treasury-cross-contract
git checkout -b feat/1042-governance-treasury-cross-contract 2>nul || git checkout feat/1042-governance-treasury-cross-contract
git add -A
git commit -m "feat(1042): governance execute Treasury actions via cross-contract calls - Closes #1042" 2>nul || echo Already committed
git push -u origin feat/1042-governance-treasury-cross-contract
echo ✓ Issue #1042 pushed
echo.

echo ════════════════════════════════════════════════════════════════
echo ALL BRANCHES PUSHED!
echo ════════════════════════════════════════════════════════════════
echo.
echo Check status:
git branch -v
echo.
echo Next: Create pull requests at:
echo https://github.com/Nuelthewave/soroban-keeper-network/pulls
echo.
pause
