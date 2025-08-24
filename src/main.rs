use actix_web::{App, HttpResponse, HttpServer, get};

/// 電源ボタンを1回押す
#[get("/api/power")]
async fn power() -> HttpResponse {
    HttpResponse::Ok().body(())
}

/// リセットボタンを1回押す
#[get("/api/reset")]
async fn reset() -> HttpResponse {
    HttpResponse::Ok().body(())
}

/// 電源ボタンを10秒押す
#[get("/api/force")]
async fn force() -> HttpResponse {
    HttpResponse::Ok().body(())
}

#[get("/")]
async fn index() -> HttpResponse {
    return HttpResponse::Ok().body("<!DOCTYPE html><html><head></head><body><h1>APIs</h1><div>/api/power<br>/api/reset<br>/api/force</div></body></html>");
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(index)
            .service(power)
            .service(reset)
            .service(force)
    })
    .bind(("0.0.0.0", 20000))?
    .run()
    .await
}
