#![allow(unused_imports)]
use serde::{Serialize, Deserialize};
use uuid::Uuid;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;

//below handlers respond to cURL calls via HTTP methods
use axum::{
    Router, routing::{get, post,put,delete},
    extract::{Path,State, Json},
    response::IntoResponse
};

#[derive(Serialize,Deserialize,Clone)]
struct Item{
    id: Uuid,
    name: String,
}
//HashMap : easy search, insert, and delete operations in O(1)
//Arc: allows multiple ownership of the same data
//Mutex: provides interior mutability, allowing safe concurrent access to the data
//implementing a simple in-memory database using HashMap
type DB = Arc<Mutex<HashMap<Uuid, Item>>>;


//implementing the CRUD Handlers
async fn create_item(
    State(db):State<DB>,
    Json(payload):Json<Item>
)->impl IntoResponse{
    let mut db = db.lock().unwrap();
    db.insert(payload.id,payload.clone());
    Json(payload)
}

// Handler to read an item 
async fn read_item(
    Path(id):Path<Uuid>,
    State(db):State<DB>
)->impl IntoResponse{
    let db = db.lock().unwrap();
    if let Some(item) = db.get(&id){
        Json(item.clone()).into_response()
    }else {
        (axum::http::StatusCode::NOT_FOUND, "Item not found").into_response()
    }
}
// Handler to update an item
async fn update_item(Path(id):Path<Uuid>,
State(db):State<DB>,
Json(payload):Json<Item>)->impl IntoResponse{
    let  mut db = db.lock().unwrap();
    if db.contains_key(&id){
        db.insert(id,payload.clone());
        return Json(payload).into_response();
    }else{
        return (axum::http::StatusCode::NOT_FOUND, "Item not found").into_response();
    }
}

//Handler to delete an item
async fn delete_item(Path(id): Path<Uuid>, State(db): State<DB>) -> impl IntoResponse {
    let mut db = db.lock().unwrap();
    if db.remove(&id).is_some() {
        (axum::http::StatusCode::OK, "Deleted").into_response()
    } else {
        (axum::http::StatusCode::NOT_FOUND, "Item not found").into_response()
    }
}


#[tokio::main]
async fn main() {
    let db: DB = Arc::new(Mutex::new(HashMap::new()));

    let app = Router::new()
        .route("/item", post(create_item))
        .route("/item/{id}", get(read_item).put(update_item).delete(delete_item))
        .with_state(db);

    println!("🚀 Server running at http://localhost:3000");

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}