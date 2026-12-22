#!/bin/bash
# Push all 4 feature branches to remote
# Usage: bash PUSH_ALL_BRANCHES.sh

echo "Pushing all 4 feature branches..."
echo ""

git push -u origin feat/1005-two-step-admin-transfer && \
git push -u origin feat/1003-remove-keeper-reward-storage && \
git push -u origin feat/1015-overflow-safe-treasury-scaling && \
git push -u origin feat/1042-governance-treasury-cross-contract

echo ""
echo "✓ All branches pushed!"
echo ""
echo "Create pull requests at:"
echo "  https://github.com/Nuelthewave/soroban-keeper-network/pulls"
