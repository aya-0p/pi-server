use std::{thread, time::Duration};

use actix_web::{App, HttpResponse, HttpServer, get};
use rppal::gpio::Gpio;

// GPIO: 上から4, 17, 27, 22

/// 電源ボタンを1回押す
#[get("/api/power")]
async fn power() -> HttpResponse {
    let gpio = Gpio::new().unwrap();
    let mut pin = gpio.get(4).unwrap().into_output();
    pin.set_high();
    thread::sleep(Duration::from_millis(500));
    pin.set_low();
    HttpResponse::Ok().body(())
}

/// リセットボタンを1回押す
#[get("/api/reset")]
async fn reset() -> HttpResponse {
    let gpio = Gpio::new().unwrap();
    let mut pin = gpio.get(17).unwrap().into_output();
    pin.set_high();
    thread::sleep(Duration::from_millis(500));
    pin.set_low();
    HttpResponse::Ok().body(())
}

/// 電源ボタンを10秒押す
#[get("/api/force")]
async fn force() -> HttpResponse {
    let gpio = Gpio::new().unwrap();
    let mut pin = gpio.get(4).unwrap().into_output();
    pin.set_high();
    thread::sleep(Duration::from_secs(10));
    pin.set_low();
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
