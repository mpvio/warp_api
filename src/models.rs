use serde::{Deserialize, Serialize};
use uuid::Uuid;

use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;

type Items = HashMap<Uuid, Item>;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Item {
    pub id: Uuid,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NewItem {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UpdateItem {
    pub title: String,
    pub body: String,
}

#[derive(Clone)]
pub struct Database {
    pub items: Arc<RwLock<Items>>,
}

impl Database {
    pub fn new() -> Self {
        Database {
            items: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}