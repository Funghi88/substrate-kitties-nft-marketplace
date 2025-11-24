use frame::prelude::*;
use frame::traits::Hash;
use frame::traits::fungible::Mutate;
use frame::traits::tokens::Preservation;
use crate::pallet::*;
use crate::Kitty;
use crate::Balance;

impl<T: Config> Pallet<T> {
	pub fn do_buy_kitty(
		buyer: T::AccountId,
		kitty_id: [u8; 32],
		max_price: Balance<T>,
	) -> DispatchResult {

		let kitty = Kitties::<T>::get(kitty_id).ok_or(Error::<T>::NoKitty)?;
		let real_price = kitty.price.ok_or(Error::<T>::NotForSale)?;
		ensure!(max_price >= real_price, Error::<T>::BidTooLow);
		ensure!(kitty.owner != buyer, Error::<T>::TransferToSelf);
		T::NativeBalance::transfer(&buyer, &kitty.owner, real_price, Preservation::Expendable)?;
		Self::do_transfer(kitty.owner.clone(), buyer.clone(), kitty_id)?;

		Self::deposit_event(Event::<T>::Sold {
			buyer,
			seller: kitty.owner,
			kitty_id,
			price: real_price,	
		});
		Ok(())
	}

	pub fn gen_dna() -> [u8; 32] {
		let unique_payload = (
			frame_system::Pallet::<T>::parent_hash(),
			frame_system::Pallet::<T>::block_number(),
			frame_system::Pallet::<T>::extrinsic_index(),
			CountForKitties::<T>::get(),
		);

		frame::primitives::BlakeTwo256::hash_of(&unique_payload).into()
	}

	pub fn mint(owner: T::AccountId, dna: [u8; 32]) -> DispatchResult {

		ensure!(!Kitties::<T>::contains_key(dna), Error::<T>::DuplicateKitty);
		let current_count: u32 = CountForKitties::<T>::get();

		let new_count = current_count.checked_add(1).ok_or(Error::<T>::TooManyKitties)?;

		let kitty = Kitty {
			dna,
			owner: owner.clone(),
			price: None,
		};

		Kitties::<T>::insert(dna, kitty);

		KittiesOwned::<T>::try_mutate(&owner, |kitties_owned| {
			let mut kitties = kitties_owned.take().unwrap_or_default();
			
			kitties.try_push(dna)
				.map_err(|_| Error::<T>::TooManyOwned)?;
			
			*kitties_owned = Some(kitties);
			
			Ok::<(), DispatchError>(())
		})?;

		CountForKitties::<T>::set(new_count);

		Self::deposit_event(Event::<T>::Created { owner });

		Ok(())
	}

	pub fn do_transfer(
		from: T::AccountId, 
		to: T::AccountId, 
		kitty_id: [u8; 32],
	) -> DispatchResult {
		ensure!(from != to, Error::<T>::TransferToSelf);
		let mut kitty = Kitties::<T>::get(kitty_id).ok_or(Error::<T>::NoKitty)?;
		ensure!(kitty.owner == from, Error::<T>::NotOwner);

		KittiesOwned::<T>::try_mutate(&to, |to_owned| {
			let mut to_kitties = to_owned.take().unwrap_or_default();
			to_kitties.try_push(kitty_id)
				.map_err(|_| Error::<T>::TooManyOwned)?;
			*to_owned = Some(to_kitties);
			Ok::<(), DispatchError>(())
		})?;

		KittiesOwned::<T>::try_mutate(&from, |from_owned| {
			let mut from_kitties = from_owned.take().unwrap_or_default();
			if let Some(index) = from_kitties.iter().position(|&id| id == kitty_id) {
				from_kitties.swap_remove(index);
			}
			*from_owned = Some(from_kitties);
			Ok::<(), DispatchError>(())
		})?;

		kitty.owner = to.clone();
		kitty.price = None;
		Kitties::<T>::insert(kitty_id, kitty);

		Self::deposit_event(Event::<T>::Transfer { 
			from, 
			to, 
			kitty_id 
		});
		Ok(())
	}

	pub fn do_set_price(
		caller: T::AccountId,
		kitty_id: [u8; 32],
		new_price: Option<Balance<T>>,
	) -> DispatchResult {
		let mut kitty = Kitties::<T>::get(kitty_id).ok_or(Error::<T>::NoKitty)?;
		ensure!(kitty.owner == caller, Error::<T>::NotOwner);
		kitty.price = new_price;
		Kitties::<T>::insert(kitty_id, kitty);
		
		Self::deposit_event(Event::<T>::PriceSet { 
			owner:caller, 
			kitty_id, 
			new_price 
		});
		Ok(())
	}
}