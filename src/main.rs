
use std::fmt::Display;

use actix_web::{body::MessageBody, dev::{ServiceRequest, ServiceResponse}, get, middleware::{from_fn, Next}, post, web::{self, get, Json}, App, Error, HttpMessage, HttpRequest, HttpResponse, HttpServer, Responder, ResponseError};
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
        .service(
            web::scope("/api/v1")
            .route("/rio", get().to(rio_api)))
        .service(web::scope("api/v2")
            .route("/cek", web::get().to(cek_request))
            .wrap(from_fn(my_middleware)))
        .service(custome_error)
        .default_service(web::to(not_found))
    })
    .bind("0.0.0.0:3030")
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

async fn rio_api(req: HttpRequest) -> impl Responder {
    // let person: Person = Person { name: "Rio Sudarsono".to_string(), age: 30 };
    // let person_json: String = serde_json::to_string(&person).unwrap();
    // HttpResponse::Ok().body(person_json)
    match req.extensions().get::<Person>() {
        Some(person) => {
            let msg = format!("Name Is: {}, Age Is: {}", person.name, person.age);
            HttpResponse::Ok().body(msg)
        }
        None => HttpResponse::Unauthorized().body("Unauthorized")
    }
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

async fn cek_request(req: HttpRequest) -> impl Responder {
    match req.extensions().get::<Person>() {
        Some(person) => {
            let msg = format!("Name Is: {}, Age Is: {}", person.name, person.age);
            HttpResponse::Ok().body(msg)
        }
        None => HttpResponse::Unauthorized().body("Unauthorized")
    }
}

async fn my_middleware(req: ServiceRequest, next: Next<impl MessageBody>) -> 
Result<ServiceResponse<impl MessageBody>, Error> {
    println!("From Middleware");
    let person = Person{name: String::from("Rio"), age: 30};
    req.extensions_mut().insert(person);
    next.call(req).await
}

#[get("/error")]
async fn custome_error() -> Result<String, MyError>{
    Err(MyError { message: "Something went wrong...". to_string() })
}

#[derive(Debug)]
struct MyError {
    message: String
}

impl  Display for MyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Error Message : {}", self.message)
    }
}

impl ResponseError for MyError{
    
}