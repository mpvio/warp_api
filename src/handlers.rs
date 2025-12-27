use uuid::Uuid;
use warp::{Filter, filters::body::{content_length_limit, json}, reject::Rejection, reply::Reply};

use crate::models::{Database, Item, NewItem, UpdateItem};


// create
pub async fn add_item_to_db(item: NewItem, db: Database) -> Result<impl Reply, Rejection> {
    let mut items = db.items.write();
    let item = Item {
        id: Uuid::new_v4(),
        title: item.title,
        body: item.body,
    };
    items.insert(item.id, item);
    Ok(warp::reply::with_status("Item added", warp::http::StatusCode::CREATED))
}

// read all
pub async fn get_items_from_db(db: Database) -> Result<impl Reply, Rejection> {
    let items = db.items.read();
    let items_vec: Vec<Item> = items.values().cloned().collect();
    Ok(warp::reply::json(&items_vec))
}

// read one
pub async fn get_item_from_db(id: Uuid, db: Database) -> Result<impl Reply, Rejection> {
    let items = db.items.read();
    if let Some(item) = items.get(&id) {
        Ok(warp::reply::json(item))
    } else {
        Err(warp::reject::not_found())
    }
}

// update
pub async fn update_item_in_db(id: Uuid, updated_item: UpdateItem, db: Database) -> Result<impl Reply, Rejection> {
    let mut items = db.items.write();
    if let Some(item) = items.get_mut(&id) {
        item.title = updated_item.title;
        item.body = updated_item.body;
        Ok(warp::reply::with_status("Item updated", warp::http::StatusCode::OK))
    } else {
        Err(warp::reject::not_found())
    }
}

// delete
pub async fn delete_item_from_db(id: Uuid, db: Database) -> Result<impl Reply, Rejection> {
    let mut items = db.items.write();
    if items.remove(&id).is_some() {
        Ok(warp::reply::with_status("Item deleted", warp::http::StatusCode::OK))
    } else {
        Err(warp::reject::not_found())
    }
}

// hello route
pub async fn hello_input(input: String) -> Result<impl Reply, Rejection> {
    Ok(format!("Hello, {}!", input))
}

// parse json body
pub fn json_body_post() -> impl Filter<Extract = (NewItem,), Error = Rejection> + Clone {
    content_length_limit(1024 * 16).and(json())
}

pub fn json_body_update() -> impl Filter<Extract = (UpdateItem,), Error = Rejection> + Clone {
    content_length_limit(1024 * 16).and(json())
}