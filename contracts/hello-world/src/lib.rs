#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Env, Map, String};

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    // Add contact
    pub fn add_contact(env: Env, name: String, info: String) {
        let key = symbol_short!("contacts");
        let mut contacts_map: Map<String, String> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        
        contacts_map.set(name.clone(), info);
        env.storage().instance().set(&key, &contacts_map);
    }

    // Get contact
    pub fn get_contact(env: Env, name: String) -> String {
        let key = symbol_short!("contacts");
        let contacts_map: Map<String, String> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        
        contacts_map.get(name).unwrap_or(String::from_str(&env, ""))
    }
}
