#![cfg(test)]

use crate as pallet_kitties;
use crate::*;
use frame::deps::frame_support::runtime;
use frame::deps::sp_io;
use frame::runtime::prelude::*;
use frame::testing_prelude::*;
use frame::traits::fungible::*;


type Balance = u64;
type Block = frame_system::mocking::MockBlock<TestRuntime>;


const ALICE: u64 = 1;
const BOB: u64 = 2;

const DEFAULT_KITTY: Kitty<TestRuntime> = Kitty {
	dna: [0u8; 32],
	owner: 0,
	price: None
};

#[runtime]
mod runtime {
	#[runtime::derive(
		RuntimeCall,
		RuntimeEvent,
		RuntimeError,
		RuntimeOrigin,
		RuntimeTask,
		RuntimeHoldReason,
		RuntimeFreezeReason
	)]
	#[runtime::runtime]
	
	pub struct TestRuntime;

	
	#[runtime::pallet_index(0)]
	pub type System = frame_system::Pallet<TestRuntime>;

	/// PalletBalances: Manages your blockchain's native currency. (i.e. DOT on Polkadot)
	#[runtime::pallet_index(1)]
	pub type PalletBalances = pallet_balances::Pallet<TestRuntime>;

	/// PalletKitties: The pallet you are building in this tutorial!
	#[runtime::pallet_index(2)]
	pub type PalletKitties = pallet_kitties::Pallet<TestRuntime>;
}


#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for TestRuntime {
	type Block = Block;
	type AccountData = pallet_balances::AccountData<Balance>;
}


#[derive_impl(pallet_balances::config_preludes::TestDefaultConfig)]
impl pallet_balances::Config for TestRuntime {
	type AccountStore = System;
	type Balance = Balance;
}


impl pallet_kitties::Config for TestRuntime {
	type RuntimeEvent = RuntimeEvent;
	type NativeBalance = PalletBalances;
}


pub fn new_test_ext() -> sp_io::TestExternalities {
	frame_system::GenesisConfig::<TestRuntime>::default()
		.build_storage()
		.unwrap()
		.into()
}

#[test]
fn starting_template_is_sane() {
	new_test_ext().execute_with(|| {
		let event = Event::<TestRuntime>::Created { owner: ALICE };
		let _runtime_event: RuntimeEvent = event.into();
		let _call = Call::<TestRuntime>::create_kitty {};
		let result = PalletKitties::create_kitty(RuntimeOrigin::signed(BOB));
		assert_ok!(result);
	});
}

#[test]
fn system_and_balances_work() {
	// This test will just sanity check that we can access `System` and `PalletBalances`.
	new_test_ext().execute_with(|| {
		// We often need to add some balance to a user to test features which needs tokens.
		assert_ok!(PalletBalances::mint_into(&ALICE, 100));
		assert_ok!(PalletBalances::mint_into(&BOB, 100));
	});
}

#[test]
fn create_kitty_checks_signed() {
	new_test_ext().execute_with(|| {
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		assert_noop!(
			PalletKitties::create_kitty(RuntimeOrigin::none()),
			DispatchError::BadOrigin
		);
	})
}

#[test]
fn create_kitty_emits_event() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		System::assert_last_event(
			Event::<TestRuntime>::Created { owner: 1 }.into()
		);
	})
}

#[test]
fn create_kitty_increments_count() {
	new_test_ext().execute_with(|| {
		assert_eq!(CountForKitties::<TestRuntime>::get(), 0);

		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		assert_eq!(CountForKitties::<TestRuntime>::get(), 1);

		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(BOB)));
		assert_eq!(CountForKitties::<TestRuntime>::get(), 2);

		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		assert_eq!(CountForKitties::<TestRuntime>::get(), 3);

	});
}

#[test]
fn kitties_have_unique_dna() {
	new_test_ext().execute_with(|| {
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(BOB)));
		
		assert_eq!(CountForKitties::<TestRuntime>::get(), 2);
	});

	
}


#[test]
fn mint_errors_when_overflow() {
	new_test_ext().execute_with(|| {
		CountForKitties::<TestRuntime>::set(u32::MAX);
		assert_noop!(
			PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)),
			Error::<TestRuntime>::TooManyKitties
		);
		assert_eq!(CountForKitties::<TestRuntime>::get(), u32::MAX);
	});
}

#[test]
fn mint_stores_kitty_in_map() {
	new_test_ext().execute_with(|| {
		assert_eq!(CountForKitties::<TestRuntime>::get(), 0);

		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));

		assert_eq!(CountForKitties::<TestRuntime>::get(), 1);

		let mut found_kitty = None;
		Kitties::<TestRuntime>::iter().for_each(|(dna, kitty)| {
			assert_eq!(kitty.owner, ALICE);
			assert_eq!(kitty.dna, dna);
			found_kitty = Some((dna, kitty));
		});
		assert!(found_kitty.is_some(), "Kitty should be stored in map");
	});
}

#[test]
fn mint_prevents_duplicate_kitty() {
	new_test_ext().execute_with(|| {
		let kitty_id = [0u8; 32];
		
		// Manually insert a kitty with a known ID
		let kitty = Kitty {
			dna: kitty_id,
			owner: ALICE,
			price: None,
		};
		Kitties::<TestRuntime>::insert(kitty_id, kitty);
		CountForKitties::<TestRuntime>::set(1);
		
		// Verify the kitty exists
		assert!(Kitties::<TestRuntime>::contains_key(kitty_id));
		
		// Try to mint another kitty with the same ID - should fail
		assert_noop!(
			PalletKitties::mint(BOB, kitty_id),
			Error::<TestRuntime>::DuplicateKitty
		);
		
		// Count should remain 1
		assert_eq!(CountForKitties::<TestRuntime>::get(), 1);
	});
}

#[test]
fn owner_can_track_kitties() {
	new_test_ext().execute_with(|| {
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));

		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(BOB)));

		let alice_kitties = KittiesOwned::<TestRuntime>::get(ALICE).unwrap();
		assert_eq!(alice_kitties.len(), 2);

		let bob_kitties = KittiesOwned::<TestRuntime>::get(BOB).unwrap();
		assert_eq!(bob_kitties.len(), 1);
		
		assert_eq!(CountForKitties::<TestRuntime>::get(), 3);
	});
}

#[test]
fn max_owned_kitties_enforced() {
	new_test_ext().execute_with(|| {
		// Create 100 kitties for Alice (the maximum allowed)
		for _ in 0..100 {
			assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		}
		
		// Verify Alice has exactly 100 kitties
		let alice_kitties = KittiesOwned::<TestRuntime>::get(ALICE).unwrap();
		assert_eq!(alice_kitties.len(), 100);
		
		// Try to create one more kitty for Alice (101st)
		// Should fail with TooManyOwned
		assert_noop!(
			PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)),
			Error::<TestRuntime>::TooManyOwned
		);
		
		// Verify Alice still has exactly 100 kitties
		let alice_kitties = KittiesOwned::<TestRuntime>::get(ALICE).unwrap();
		assert_eq!(alice_kitties.len(), 100);
		
		// Bob should still be able to create kitties
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(BOB)));
		let bob_kitties = KittiesOwned::<TestRuntime>::get(BOB).unwrap();
		assert_eq!(bob_kitties.len(), 1);
	});
}

#[test]
fn transfer_extrinsic_exists() {
	new_test_ext().execute_with(|| {
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		let alice_kitties = KittiesOwned::<TestRuntime>::get(ALICE).unwrap();
		let kitty_id = alice_kitties[0];

		assert_ok!(PalletKitties::transfer(
			RuntimeOrigin::signed(ALICE), 
			BOB, 
			kitty_id
		));
	});
}

#[test]
fn transfer_resets_price() {
	new_test_ext().execute_with(|| {
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		let alice_kitties = KittiesOwned::<TestRuntime>::get(ALICE).unwrap();
		let kitty_id = alice_kitties[0];

		let kitty = Kitties::<TestRuntime>::get(kitty_id).unwrap();
		assert_eq!(kitty.price, None);

		let mut kitty = Kitties::<TestRuntime>::get(kitty_id).unwrap();
		kitty.price = Some(100);
		Kitties::<TestRuntime>::insert(kitty_id, kitty);

		let kitty = Kitties::<TestRuntime>::get(kitty_id).unwrap();
		assert_eq!(kitty.price, Some(100));

		assert_ok!(PalletKitties::transfer(
			RuntimeOrigin::signed(ALICE), 
			BOB, 
			kitty_id
		));

		let kitty = Kitties::<TestRuntime>::get(kitty_id).unwrap();
		assert_eq!(kitty.price, None);
		assert_eq!(kitty.owner, BOB);
	});
}

#[test]
fn set_price_extrinsic_exists() {
	new_test_ext().execute_with(|| {
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		let alice_kitties = KittiesOwned::<TestRuntime>::get(ALICE).unwrap();
		let kitty_id = alice_kitties[0];

		assert_ok!(PalletKitties::set_price(
			RuntimeOrigin::signed(ALICE), 
			kitty_id, 
			Some(100)
		));
		assert_ok!(PalletKitties::set_price(
			RuntimeOrigin::signed(ALICE), 
			kitty_id, 
			None
		));
	});
}

#[test]
fn set_price_works() {
	new_test_ext().execute_with(|| {
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		let alice_kitties = KittiesOwned::<TestRuntime>::get(ALICE).unwrap();
		let kitty_id = alice_kitties[0];

		let kitty = Kitties::<TestRuntime>::get(kitty_id).unwrap();
		assert_eq!(kitty.price, None);

		assert_ok!(PalletKitties::set_price(
			RuntimeOrigin::signed(ALICE), 
			kitty_id, 
			Some(100)
		));

		let kitty = Kitties::<TestRuntime>::get(kitty_id).unwrap();
		assert_eq!(kitty.price, Some(100));

		assert_ok!(PalletKitties::set_price(
			RuntimeOrigin::signed(ALICE), 
			kitty_id, 
			Some(50)
		));

		let kitty = Kitties::<TestRuntime>::get(kitty_id).unwrap();
		assert_eq!(kitty.price, Some(50));

		assert_ok!(PalletKitties::set_price(
			RuntimeOrigin::signed(ALICE), 
			kitty_id, 
			None
		));

		let kitty = Kitties::<TestRuntime>::get(kitty_id).unwrap();
		assert_eq!(kitty.price, None);
	});
}

#[test]
fn set_price_for_non_existent_kitty_fails() {
	new_test_ext().execute_with(|| {
		let fake_kitty_id = [99u8; 32];
		assert_noop!(
			PalletKitties::set_price(
				RuntimeOrigin::signed(ALICE), 
				fake_kitty_id, 
				Some(100)
			),
			Error::<TestRuntime>::NoKitty
		);
	});
}

#[test]
fn set_price_by_non_owner_fails() {
	new_test_ext().execute_with(|| {
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		let alice_kitties = KittiesOwned::<TestRuntime>::get(ALICE).unwrap();
		let kitty_id = alice_kitties[0];

		assert_noop!(
			PalletKitties::set_price(
				RuntimeOrigin::signed(BOB), 
				kitty_id, 
				Some(100)
			),
			Error::<TestRuntime>::NotOwner
		);
		let kitty = Kitties::<TestRuntime>::get(kitty_id).unwrap();
		assert_eq!(kitty.price, None);
	});
}

#[test]
fn set_price_emits_event() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		let alice_kitties = KittiesOwned::<TestRuntime>::get(ALICE).unwrap();
		let kitty_id = alice_kitties[0];

		assert_ok!(PalletKitties::set_price(
			RuntimeOrigin::signed(ALICE), 
			kitty_id, 
			Some(100)
		));
		System::assert_last_event(
			Event::<TestRuntime>::PriceSet { 
				owner: ALICE,
				kitty_id, 
				new_price: Some(100) 
			}.into()
		);
	});
}

#[test]
fn buy_kitty_extrinsic_exists() {
	new_test_ext().execute_with(|| {
		assert_ok!(PalletBalances::mint_into(&BOB, 100));
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));

		let alice_kitties = KittiesOwned::<TestRuntime>::get(ALICE).unwrap();
		let kitty_id = alice_kitties[0];

		assert_ok!(PalletKitties::set_price(
			RuntimeOrigin::signed(ALICE), 
			kitty_id, 
			Some(100)
		));
		assert_ok!(PalletKitties::buy_kitty(
			RuntimeOrigin::signed(BOB), 
			kitty_id, 
			150
		));
	});
}

#[test]
fn buy_kitty_works() {
	new_test_ext().execute_with(|| {
		assert_ok!(PalletBalances::mint_into(&BOB, 1000));
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		let alice_kitties = KittiesOwned::<TestRuntime>::get(ALICE).unwrap();
		let kitty_id = alice_kitties[0];

		assert_ok!(PalletKitties::set_price(
			RuntimeOrigin::signed(ALICE),
			kitty_id,
			Some(100)
		));

		assert_eq!(PalletBalances::balance(&ALICE), 0);
		assert_eq!(PalletBalances::balance(&BOB), 1000);
		
		assert_ok!(PalletKitties::buy_kitty(
			RuntimeOrigin::signed(BOB),
			kitty_id,
			150
		));

		let kitty = Kitties::<TestRuntime>::get(kitty_id).unwrap();
		assert_eq!(kitty.owner, BOB);
		assert_eq!(kitty.price, None);
		assert_eq!(PalletBalances::balance(&ALICE), 100);
		assert_eq!(PalletBalances::balance(&BOB), 900);

		let alice_kitties = KittiesOwned::<TestRuntime>::get(ALICE).unwrap();
		assert_eq!(alice_kitties.len(), 0);
		let bob_kitties = KittiesOwned::<TestRuntime>::get(BOB).unwrap();
		assert_eq!(bob_kitties.len(), 1);
		assert_eq!(bob_kitties[0], kitty_id);
	});
}

#[test]
fn buy_kitty_not_for_sale_fails() {
	new_test_ext().execute_with(|| {
		assert_ok!(PalletBalances::mint_into(&BOB, 100));
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		let alice_kitties = KittiesOwned::<TestRuntime>::get(ALICE).unwrap();
		let kitty_id = alice_kitties[0];

		assert_noop!(
			PalletKitties::buy_kitty(
				RuntimeOrigin::signed(BOB),
				kitty_id,
				100
				),
			Error::<TestRuntime>::NotForSale
		);
	});
}

#[test]
fn buy_kitty_bid_too_low_fails() {
	new_test_ext().execute_with(|| {
		assert_ok!(PalletBalances::mint_into(&BOB, 100));
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		let alice_kitties = KittiesOwned::<TestRuntime>::get(ALICE).unwrap();
		let kitty_id = alice_kitties[0];

		assert_ok!(PalletKitties::set_price(
			RuntimeOrigin::signed(ALICE),
			kitty_id,
			Some(100)
		));

		assert_noop!(
			PalletKitties::buy_kitty(
				RuntimeOrigin::signed(BOB),
				kitty_id,
				50
				),
			Error::<TestRuntime>::BidTooLow
		);
	});
}

#[test]
fn buy_own_kitty_fails() {
	new_test_ext().execute_with(|| {
		assert_ok!(PalletBalances::mint_into(&ALICE, 100));
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		let alice_kitties = KittiesOwned::<TestRuntime>::get(ALICE).unwrap();
		let kitty_id = alice_kitties[0];
		
		assert_ok!(PalletKitties::set_price(
			RuntimeOrigin::signed(ALICE),
			kitty_id,
			Some(100)
		));

		assert_noop!(
			PalletKitties::buy_kitty(
				RuntimeOrigin::signed(ALICE),
				kitty_id,
				100
				),
			Error::<TestRuntime>::TransferToSelf
		);
	});
}

#[test]
fn buy_kitty_insufficient_balance_fails() {
	new_test_ext().execute_with(|| {
		assert_ok!(PalletBalances::mint_into(&BOB, 50));
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		let alice_kitties = KittiesOwned::<TestRuntime>::get(ALICE).unwrap();
		let kitty_id = alice_kitties[0];

		assert_ok!(PalletKitties::set_price(
			RuntimeOrigin::signed(ALICE),
			kitty_id,
			Some(100)
		));

		let result = PalletKitties::buy_kitty(
			RuntimeOrigin::signed(BOB),
			kitty_id,
			100
		);
		assert!(result.is_err());
// Check that it's an error indicating insufficient funds
// Can be either Arithmetic(Underflow) or Token error
match result.unwrap_err() {
    DispatchError::Arithmetic(_) => {
        // Arithmetic error (like Underflow) indicates insufficient balance
    },
    DispatchError::Token(_) => {
        // Token error also indicates insufficient funds
    },
    other => {
        panic!("Expected insufficient funds error (Arithmetic or Token), got: {:?}", other);
    },
}
	});
}

#[test]
fn buy_kitty_emits_correct_event() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		assert_ok!(PalletBalances::mint_into(&BOB, 100));
		assert_ok!(PalletKitties::create_kitty(RuntimeOrigin::signed(ALICE)));
		let alice_kitties = KittiesOwned::<TestRuntime>::get(ALICE).unwrap();
		let kitty_id = alice_kitties[0];

		assert_ok!(PalletKitties::set_price(
			RuntimeOrigin::signed(ALICE),
			kitty_id,
			Some(100)
		));
		assert_ok!(PalletKitties::buy_kitty(
			RuntimeOrigin::signed(BOB),
			kitty_id,
			150
		));
		System::assert_last_event(
			Event::<TestRuntime>::Sold { 
				buyer: BOB,
				seller: ALICE,
				kitty_id,
				price: 100
			}.into()
		);
	});
}