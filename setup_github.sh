#!/bin/bash
# Script untuk setup & push ke GitHub
# Ganti YOUR_USERNAME dengan username GitHub kamu

REPO_NAME="rpow2-rust"
GITHUB_USER="YOUR_USERNAME"

echo "📦 Initializing git..."
git init
git add .
git commit -m "feat: initial rpow2-rust — Reusable PoW rebuilt in Rust

- SHA-256 mining engine (single-thread + rayon parallel)
- Token exchange chain (RPOW concept by Hal Finney)
- Double-spend protection via sled embedded DB
- Axum REST API: /mint, /exchange, /verify
- Release profile with LTO for max performance"

echo ""
echo "🔗 Now create repo on GitHub:"
echo "   https://github.com/new"
echo "   Name: $REPO_NAME"
echo "   Visibility: Public"
echo ""
echo "Then run:"
echo "   git remote add origin https://github.com/$GITHUB_USER/$REPO_NAME.git"
echo "   git branch -M main"
echo "   git push -u origin main"
