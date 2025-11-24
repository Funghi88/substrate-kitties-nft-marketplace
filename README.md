# Substrate Collectables Workshop - Kitty NFT Marketplace

A complete Substrate pallet implementation for a Non-Fungible Token (NFT) marketplace, built as part of the Substrate Collectables Workshop. This pallet allows users to create, transfer, price, and trade unique digital kitties on a blockchain.

## 📋 Table of Contents

- [Overview](#overview)
- [Features](#features)
- [Project Structure](#project-structure)
- [Implementation Details](#implementation-details)
- [Testing](#testing)
- [Setup & Installation](#setup--installation)
- [Usage](#usage)
- [Key Concepts Learned](#key-concepts-learned)
- [Troubleshooting](#troubleshooting)

## 🎯 Overview

This project implements a complete NFT marketplace pallet using the [Polkadot SDK](https://github.com/paritytech/polkadot-sdk) and FRAME (Framework for Runtime Aggregation of Modularized Entities). The pallet enables:

- **Creation** of unique digital kitties with unique DNA
- **Ownership tracking** for each user
- **Transfer** of kitties between accounts
- **Pricing** mechanism for selling kitties
- **Marketplace** functionality for buying and selling

## ✨ Features

### Core Functionality

1. **Create Kitty** (`create_kitty`)
   - Generates unique DNA for each kitty using cryptographic hashing
   - Tracks ownership and maintains a global count
   - Enforces maximum ownership limits (100 kitties per user)

2. **Transfer Kitty** (`transfer`)
   - Transfers ownership from one account to another
   - Automatically resets price when transferred
   - Updates ownership tracking for both parties

3. **Set Price** (`set_price`)
   - Allows owners to set a price for their kitty
   - Can remove from sale by setting price to `None`
   - Only the owner can set the price

4. **Buy Kitty** (`buy_kitty`)
   - Enables marketplace transactions
   - Transfers balance from buyer to seller
   - Automatically transfers kitty ownership
   - Validates sufficient balance and bid amount

### Safety Features

- **Duplicate Prevention**: Ensures each kitty has unique DNA
- **Ownership Limits**: Maximum 100 kitties per account
- **Global Limits**: Prevents integer overflow on total count
- **Balance Validation**: Checks sufficient funds before transactions
- **Access Control**: Only owners can set prices and transfer their kitties

## 📁 Project Structure

```
substrate-collectables-workshop/
├── Cargo.toml          # Project dependencies and metadata
├── rustfmt.toml        # Rust formatting configuration
├── README.md           # This file
└── src/
    ├── lib.rs          # Main pallet definition, storage, events, errors
    ├── impls.rs        # Implementation logic (mint, transfer, buy, etc.)
    └── tests.rs        # Comprehensive test suite (27 tests)
```

## 🔧 Implementation Details

### Data Structures

#### Kitty Struct
```rust
pub struct Kitty<T: Config> {
    pub dna: [u8; 32],              // Unique 32-byte DNA identifier
    pub owner: T::AccountId,        // Current owner account
    pub price: Option<Balance<T>>,  // Optional sale price
}
```

### Storage Items

1. **CountForKitties**: `StorageValue<u32>`
   - Tracks total number of kitties created
   - Used for overflow protection

2. **Kitties**: `StorageMap<[u8; 32], Kitty<T>>`
   - Maps kitty DNA to kitty data
   - Primary storage for all kitties

3. **KittiesOwned**: `StorageMap<AccountId, BoundedVec<[u8; 32], 100>>`
   - Tracks which kitties each account owns
   - Enforces 100 kitty limit per account
   - Uses `BoundedVec` for size constraints

### Events

- `Created`: Emitted when a new kitty is minted
- `Transfer`: Emitted when a kitty is transferred
- `PriceSet`: Emitted when a price is set or removed
- `Sold`: Emitted when a kitty is purchased

### Errors

- `TooManyKitties`: Global count limit reached
- `NoKitty`: Kitty doesn't exist
- `DuplicateKitty`: Attempted to create duplicate DNA
- `TooManyOwned`: User owns maximum kitties (100)
- `NotOwner`: User is not the owner
- `TransferToSelf`: Attempted to transfer to self
- `NotForSale`: Kitty has no price set
- `BidTooLow`: Bid is less than asking price

### Key Functions

#### DNA Generation
```rust
pub fn gen_dna() -> [u8; 32]
```
Generates unique DNA by hashing:
- Parent block hash
- Current block number
- Extrinsic index
- Current kitty count

This ensures uniqueness and determinism.

#### Mint Function
```rust
pub fn mint(owner: T::AccountId, dna: [u8; 32]) -> DispatchResult
```
- Validates no duplicate DNA
- Increments global count (with overflow check)
- Creates and stores kitty
- Updates ownership tracking
- Emits `Created` event

#### Transfer Function
```rust
pub fn do_transfer(from: T::AccountId, to: T::AccountId, kitty_id: [u8; 32]) -> DispatchResult
```
- Validates kitty exists and ownership
- Updates ownership in `Kitties` storage
- Removes from sender's `KittiesOwned`
- Adds to receiver's `KittiesOwned`
- Resets price to `None`
- Emits `Transfer` event

#### Buy Function
```rust
pub fn do_buy_kitty(buyer: T::AccountId, kitty_id: [u8; 32], max_price: Balance<T>) -> DispatchResult
```
- Validates kitty exists and is for sale
- Checks bid is sufficient
- Transfers balance using `Preservation::Expendable`
- Transfers kitty ownership
- Emits `Sold` event

## 🧪 Testing

The project includes a comprehensive test suite with **27 tests** covering:

### Test Categories

1. **Basic Functionality** (9 tests)
   - Template sanity checks
   - System and balance integration
   - Kitty creation and counting
   - Unique DNA generation

2. **Transfer Tests** (2 tests)
   - Transfer extrinsic existence
   - Price reset on transfer

3. **Pricing Tests** (5 tests)
   - Set price functionality
   - Price setting by non-owner (should fail)
   - Price setting for non-existent kitty (should fail)
   - Price event emission

4. **Marketplace Tests** (6 tests)
   - Buy kitty functionality
   - Buy kitty not for sale (should fail)
   - Bid too low (should fail)
   - Buying own kitty (should fail)
   - Insufficient balance (should fail)
   - Event emission on sale

5. **Edge Cases** (5 tests)
   - Maximum owned kitties enforcement
   - Duplicate kitty prevention
   - Overflow protection
   - Storage verification

### Running Tests

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_name
```

All tests should pass without warnings or errors.

## 🚀 Setup & Installation

### Prerequisites

1. **Rust Toolchain**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   rustup update
   ```

2. **Substrate Prerequisites**
   Follow the [official installation guide](https://docs.substrate.io/install/)

### Installation

1. **Clone the repository**
   ```bash
   git clone https://github.com/Funghi88/substrate-kitties-nft-marketplace.git
   cd substrate-kitties-nft-marketplace
   ```

2. **Build the project**
   ```bash
   cargo build
   ```

3. **Run tests**
   ```bash
   cargo test
   ```

4. **Format code** (optional but recommended)
   ```bash
   rustup component add rustfmt --toolchain nightly
   cargo +nightly fmt
   ```

5. **Run clippy** (optional but recommended)
   ```bash
   rustup component add clippy
   cargo +nightly clippy
   ```

## 💡 Usage

### Integration into a Runtime

To use this pallet in a Substrate runtime:

1. **Add to `Cargo.toml`**
   ```toml
   [dependencies]
   pallet-kitties = { path = "../pallet-kitties", default-features = false }
   ```

2. **Configure in Runtime**
   ```rust
   impl pallet_kitties::Config for Runtime {
       type RuntimeEvent = RuntimeEvent;
       type NativeBalance = pallet_balances::Pallet<Runtime>;
   }
   ```

3. **Add to Runtime**
   ```rust
   construct_runtime!(
       pub enum Runtime {
           // ... other pallets
           Kitties: pallet_kitties,
       }
   );
   ```

### Extrinsic Calls

```rust
// Create a new kitty
Kitties::create_kitty(origin)

// Transfer a kitty
Kitties::transfer(origin, to, kitty_id)

// Set price
Kitties::set_price(origin, kitty_id, Some(price))

// Buy a kitty
Kitties::buy_kitty(origin, kitty_id, max_price)
```

## 🎓 Key Concepts Learned

### FRAME Pallet Development

1. **Storage Patterns**
   - `StorageValue`: Single value storage
   - `StorageMap`: Key-value mapping
   - `BoundedVec`: Size-constrained vectors

2. **Error Handling**
   - Custom error types
   - `ensure!` macro for conditions
   - `ok_or()` for Option handling

3. **Event System**
   - Event emission
   - Event indexing
   - Event filtering

4. **Balance Management**
   - Fungible trait usage
   - `Preservation::Expendable` vs `Preservation::Preserve`
   - Balance transfers

5. **Testing Patterns**
   - Mock runtime setup
   - Test externalities
   - Assert macros (`assert_ok!`, `assert_noop!`)

### Substrate-Specific Concepts

- **No-std Environment**: Code must compile in `no_std`
- **Type System**: Generic config traits
- **Storage Hashing**: `Blake2_128Concat` for maps
- **SCALE Encoding**: Automatic encoding/decoding
- **Runtime Integration**: Pallet configuration

## 🐛 Troubleshooting

### Common Issues

1. **Compilation Errors**
   - Ensure Rust toolchain is up to date: `rustup update`
   - Check Substrate version compatibility

2. **Test Failures**
   - Run `cargo clean` and rebuild
   - Check that all dependencies are properly configured

3. **Balance Transfer Errors**
   - Ensure `Preservation::Expendable` is used for purchases
   - Verify sufficient balance before transfers

4. **Storage Errors**
   - Check that storage items are properly initialized
   - Verify key types match storage definitions

## 📚 Resources

- [Substrate Documentation](https://docs.substrate.io/)
- [Polkadot SDK](https://github.com/paritytech/polkadot-sdk)
- [FRAME Pallet Development](https://docs.substrate.io/fundamentals/runtime-development/)
- [Substrate Collectables Workshop](https://www.shawntabrizi.com/substrate-collectables-workshop/)

## 👤 Author

Built as part of the Substrate Collectables Workshop tutorial.

## 📄 License

This project is part of a tutorial and is provided for educational purposes.

## 🙏 Acknowledgments

- Original workshop by [Shawn Tabrizi](https://github.com/shawntabrizi)
- Substrate and Polkadot development teams
- The Rust and Web3 communities

---

**Note**: This is a learning project. For production use, additional security audits and optimizations would be required.
