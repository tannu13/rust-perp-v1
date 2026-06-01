use crate::models::create_store::create_exchange_store;

mod models;

fn main() {
    let store = create_exchange_store();

    println!("{:#?}", store)
}
