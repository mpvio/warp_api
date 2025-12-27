use uuid::Uuid;
use warp::{Filter, reject::Rejection, reply::Reply};

use crate::handlers::{
    add_item_to_db, 
    get_items_from_db,
    get_item_from_db, 
    update_item_in_db,
    delete_item_from_db,
    hello_input, 
    json_body_post, 
    json_body_update
};
use crate::models::Database;

pub async fn routes(db: Database) -> impl Filter<Extract = impl Reply, Error = Rejection> + Clone {
    let db_filter = warp::any().map(move || db.clone());

    let add_item = warp::post()
        .and(warp::path("items"))
        .and(json_body_post())
        .and(db_filter.clone())
        .and_then(add_item_to_db);

    let get_items = warp::get()
        .and(warp::path("items"))
        .and(db_filter.clone())
        .and_then(get_items_from_db);

    let get_item = warp::get()
        .and(warp::path!("items" / Uuid))
        .and(db_filter.clone())
        .and_then(get_item_from_db);

    let update_item = warp::put()
        .and(warp::path!("items" / Uuid))
        .and(json_body_update())
        .and(db_filter.clone())
        .and_then(update_item_in_db);

    let delete_item = warp::delete()
        .and(warp::path!("items" / Uuid))
        .and(db_filter.clone())
        .and_then(delete_item_from_db);

    let hello = warp::path!("hello" / String)
        .and_then(hello_input);

    add_item.or(get_items).or(get_item).or(update_item).or(delete_item).or(hello)
}

