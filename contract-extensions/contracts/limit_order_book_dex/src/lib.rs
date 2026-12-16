#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! Minimal limit order book: makers post orders, takers fill them fully or partly. No value is moved.

#[ink::contract]
mod limit_order_book_dex {
    use ink::storage::Mapping;

    #[derive(Debug, Clone, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout))]
    pub struct Order {
        pub maker: AccountId,
        pub is_buy: bool,
        pub price: Balance,
        pub remaining: Balance,
    }

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        InvalidOrder,
        NotFound,
        Unauthorized,
        TooMuch,
    }

    #[ink(storage)]
    pub struct LimitOrderBookDex {
        next_id: u64,
        orders: Mapping<u64, Order>,
    }

    impl LimitOrderBookDex {
        #[ink(constructor)]
        pub fn new() -> Self { Self { next_id: 0, orders: Mapping::default() } }

        #[ink(message)]
        pub fn place(&mut self, is_buy: bool, price: Balance, amount: Balance) -> Result<u64, Error> {
            if price == 0 || amount == 0 { return Err(Error::InvalidOrder); }
            let id = self.next_id;
            self.next_id = id.saturating_add(1);
            let maker = self.env().caller();
            self.orders.insert(id, &Order { maker, is_buy, price, remaining: amount });
            Ok(id)
        }

        #[ink(message)]
        pub fn fill(&mut self, id: u64, amount: Balance) -> Result<(), Error> {
            let mut order = self.orders.get(id).ok_or(Error::NotFound)?;
            if self.env().caller() == order.maker { return Err(Error::Unauthorized); }
            if amount == 0 { return Err(Error::InvalidOrder); }
            order.remaining = order.remaining.checked_sub(amount).ok_or(Error::TooMuch)?;
            if order.remaining == 0 {
                self.orders.remove(id);
            } else {
                self.orders.insert(id, &order);
            }
            Ok(())
        }

        #[ink(message)]
        pub fn cancel(&mut self, id: u64) -> Result<(), Error> {
            let order = self.orders.get(id).ok_or(Error::NotFound)?;
            if self.env().caller() != order.maker { return Err(Error::Unauthorized); }
            self.orders.remove(id);
            Ok(())
        }

        #[ink(message)]
        pub fn order(&self, id: u64) -> Option<Order> { self.orders.get(id) }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn accounts() -> ink::env::test::DefaultAccounts<ink::env::DefaultEnvironment> {
            ink::env::test::default_accounts::<ink::env::DefaultEnvironment>()
        }

        fn set_caller(caller: AccountId) {
            ink::env::test::set_caller::<ink::env::DefaultEnvironment>(caller);
        }

        #[ink::test]
        fn order_fills_in_parts() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = LimitOrderBookDex::new();
            let id = c.place(false, 10, 5).unwrap();
            set_caller(a.bob);
            c.fill(id, 2).unwrap();
            assert_eq!(c.order(id).unwrap().remaining, 3);
            c.fill(id, 3).unwrap();
            assert_eq!(c.order(id), None);
        }

        #[ink::test]
        fn only_maker_cancels_and_cannot_self_fill() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = LimitOrderBookDex::new();
            let id = c.place(true, 10, 5).unwrap();
            assert_eq!(c.fill(id, 1), Err(Error::Unauthorized));
            set_caller(a.bob);
            assert_eq!(c.cancel(id), Err(Error::Unauthorized));
        }

        #[ink::test]
        fn invalid_orders_and_fills_are_rejected() {
            let a = accounts();
            set_caller(a.alice);
            let mut c = LimitOrderBookDex::new();
            assert_eq!(c.place(true, 0, 1), Err(Error::InvalidOrder));
            let id = c.place(true, 1, 1).unwrap();
            set_caller(a.bob);
            assert_eq!(c.fill(id, 2), Err(Error::TooMuch));
            assert_eq!(c.fill(9, 1), Err(Error::NotFound));
        }
    }
}
