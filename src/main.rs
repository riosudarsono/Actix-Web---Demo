
use actix_web::{get, post, web::{self, get, Json}, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};

#[actix_web::main]
async fn main() {
    HttpServer::new(|| {
        App::new()
        .route("/", get().to(|| async {HttpResponse::Ok().body("Home")}))
        .service(rio)
        .service(user)
        .service(filter)
        .service(create)
        .default_service(web::to(not_found))
    })
    .bind("0.0.0.0:3000")
    .unwrap()
    .run()
    .await
    .unwrap()
}

#[get("/rio")]
async fn rio() -> impl Responder {
    let person: Person = Person { name: "Rio Sudarsono".to_string(), age: 30 };
    let person_json: String = serde_json::to_string(&person).unwrap();
    HttpResponse::Ok().body(person_json)
}

#[get("/user/{id}")]
async fn user(path: web::Path<i32>) -> impl Responder {
    let id: i32 = path.into_inner();
    let msg: String = format!("User ID adalah {}", id);
    HttpResponse::Ok().body(msg)
}

#[get("/filter")]
async fn filter(data: web::Query<User>) -> impl Responder {
    let msg: String = format!("Name: {}, Age: {}", data.name, data.age);
    HttpResponse::Ok().body(msg)
}

#[derive(Deserialize)]
struct User {
    name: String,
    age: i32
}

#[post("/create")]
async fn create(data: Json<User>) -> impl Responder {
    let msg: String = format!("Name: {}, Age: {}", data.name, data.age);
    HttpResponse::Ok().body(msg)
}

#[derive(Serialize)]
struct Person {
    name: String,
    age: i32
}

async fn not_found() -> impl Responder {
    HttpResponse::NotFound().body("Not Found")
}



