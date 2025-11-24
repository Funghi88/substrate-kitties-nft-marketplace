# GitHub Repository Setup Instructions

Follow these steps to push your Substrate Kitties NFT Marketplace to GitHub.

## Step 1: Create a New Repository on GitHub

1. Go to https://github.com/Funghi88
2. Click the "+" icon in the top right corner
3. Select "New repository"
4. Repository name: `substrate-kitties-nft-marketplace`
5. Description: `A complete Substrate pallet for an NFT marketplace - Substrate Collectables Workshop`
6. Set visibility (Public or Private)
7. **DO NOT** initialize with README, .gitignore, or license (we already have these)
8. Click "Create repository"

## Step 2: Initialize Git and Push to GitHub

Run these commands in your project directory:

```bash
# Navigate to project directory
cd /Users/annabellelee/substrate-collectables-workshop/substrate-collectables-workshop

# Initialize git (if not already initialized)
git init

# Add all files
git add .

# Create initial commit
git commit -m "Initial commit: Complete Substrate Kitties NFT Marketplace pallet

- Implemented create_kitty, transfer, set_price, and buy_kitty functions
- Added comprehensive test suite with 27 tests
- Includes ownership tracking, pricing, and marketplace functionality
- Built as part of Substrate Collectables Workshop"

# Add remote repository (replace with your actual repo URL)
git remote add origin https://github.com/Funghi88/substrate-kitties-nft-marketplace.git

# Push to GitHub
git branch -M main
git push -u origin main
```

## Step 3: Verify

1. Visit your repository: https://github.com/Funghi88/substrate-kitties-nft-marketplace
2. Verify all files are present
3. Check that README.md displays correctly

## Optional: Add Topics/Tags

On your GitHub repository page:
1. Click the gear icon next to "About"
2. Add topics: `substrate`, `polkadot`, `blockchain`, `nft`, `rust`, `frame`, `pallet`, `web3`

## Optional: Add Badges

You can add badges to your README by adding this at the top (after the title):

```markdown
![Rust](https://img.shields.io/badge/rust-1.70+-orange.svg)
![Substrate](https://img.shields.io/badge/substrate-3.0-blue.svg)
![License](https://img.shields.io/badge/license-MIT-green.svg)
```

## Troubleshooting

If you get authentication errors:
- Use GitHub CLI: `gh auth login`
- Or use SSH: `git remote set-url origin git@github.com:Funghi88/substrate-kitties-nft-marketplace.git`

If you need to update the repository later:
```bash
git add .
git commit -m "Your commit message"
git push
```

