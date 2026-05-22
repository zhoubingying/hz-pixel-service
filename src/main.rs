mod utils;

use utils::HzPixelUtils;
use utils::EnPixelUtils;


use axum::{
    extract::Query,
    response::{Json, Response},
    routing::get,
    Router,
};
use axum::http::{header, StatusCode};
use std::collections::HashMap;
use std::time::Duration;
use serde::Serialize;
use tower_http::cors::{Any, CorsLayer};
use moka::sync::Cache as CaptchaCache;


#[derive(Serialize)]
struct HzPixelExtractorResponse {
    code: i32,
    service: String,
    chinese_str: String,
    font_size: f32,
    pixel_str: String,
}

#[derive(Serialize)]
struct EnPixelExtractorResponse {
    code: i32,
    service: String,
    english_str: String,
    font_size: f32,
    pixel_str: String,
}

#[derive(Serialize)]
struct HealthResponse {
    service: String,
    version: String,
}

#[derive(Serialize)]
struct NormalResponse {
    service: String,
    a: i32,
    b: i32,
    value: i32,
}

async fn version_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        service: "HanziPixelExtractorService".to_string(),
        version: "1.0.0".to_string(),
    })
}

async fn add(Query(params): Query<HashMap<String, String>>) -> Json<NormalResponse> {        
    let a = params.get("a").unwrap_or(&"default".to_string()).clone().parse::<i32>().unwrap_or(16); 
    let b = params.get("b").unwrap_or(&"default".to_string()).clone().parse::<i32>().unwrap_or(16);

    let _value = EnPixelUtils::add(a, b);  // Direct call, no match needed
    
    Json(NormalResponse {
        service: "EnPixelExtractorService".to_string(),
        a,
        b,
        value: _value,
    })
}

async fn extract_ch_pixel(Query(params): Query<HashMap<String, String>>) -> Json<HzPixelExtractorResponse> {        
    let chinese_str = params.get("chinese_str").unwrap_or(&"default".to_string()).clone(); 
    let font_size = params.get("font_size").unwrap_or(&"default".to_string()).clone().parse::<f32>().unwrap_or(16.0);
    
    match HzPixelUtils::extract_chinese_pixel(&chinese_str, "single_char.png", font_size) {    
        Ok(_str) => Json(HzPixelExtractorResponse {
            code: 0,
            service: "HanziPixelExtractorService".to_string(),
            chinese_str,
            font_size,
            pixel_str: _str,
        }),
        Err(e) => Json(HzPixelExtractorResponse {
            code: 1,
            service: "HanziPixelExtractorService".to_string(),
            chinese_str,
            font_size,
            pixel_str: e.to_string(),
        }),
    }
}

async fn extract_ch_pixel_file(Query(params): Query<HashMap<String, String>>) -> Response {        
    let chinese_str = params.get("chinese_str").unwrap_or(&"default".to_string()).clone(); 
    let font_size = params.get("font_size").unwrap_or(&"default".to_string()).clone().parse::<f32>().unwrap_or(16.0);
    
    match HzPixelUtils::extract_chinese_pixel(&chinese_str, "single_char.png", font_size) {    
        Ok(h_content) => {
            let filename = format!("font_{}.h", font_size as u32);
            Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "text/x-csrc")
                .header(header::CONTENT_DISPOSITION, format!("attachment; filename=\"{}\"", filename))
                .body(h_content.into())
                .unwrap()
        },
        Err(e) => {
            let error_msg = format!("Error: {}", e.to_string());
            Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .header(header::CONTENT_TYPE, "text/plain")
                .body(error_msg.into())
                .unwrap()
        },
    }
}

async fn extract_en_pixel(Query(params): Query<HashMap<String, String>>) -> Json<EnPixelExtractorResponse> {        
    let english_str = params.get("english_str").unwrap_or(&"default".to_string()).clone(); 
    let font_size = params.get("font_size").unwrap_or(&"default".to_string()).clone().parse::<f32>().unwrap_or(16.0);
    
    match EnPixelUtils::extract_en_pixel(&english_str, "single_char.png", font_size) {    
        Ok(_str) => Json(EnPixelExtractorResponse {
            code: 0,
            service: "HzPixelExtractorService".to_string(),
            english_str,
            font_size,
            pixel_str: _str,
        }),
        Err(e) => Json(EnPixelExtractorResponse {
            code: 1,
            service: "HzPixelExtractorService".to_string(),
            english_str,
            font_size,
            pixel_str: e.to_string(),
        }),
    }
}

async fn extract_en_pixel_file(Query(params): Query<HashMap<String, String>>) -> Response {        
    let english_str = params.get("english_str").unwrap_or(&"default".to_string()).clone(); 
    let font_size = params.get("font_size").unwrap_or(&"default".to_string()).clone().parse::<f32>().unwrap_or(16.0);
    
    match EnPixelUtils::extract_en_pixel(&english_str, "single_char.png", font_size) {    
        Ok(h_content) => {
            let filename = format!("font_{}.h", font_size as u32);
            Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "text/x-csrc")
                .header(header::CONTENT_DISPOSITION, format!("attachment; filename=\"{}\"", filename))
                .body(h_content.into())
                .unwrap()
        },
        Err(e) => {
            let error_msg = format!("Error: {}", e.to_string());
            Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .header(header::CONTENT_TYPE, "text/plain")
                .body(error_msg.into())
                .unwrap()
        },
    }
}


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();    

    let port = std::env::var("APP_PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse::<u16>()
        .unwrap_or(8080);

    let addr = format!("0.0.0.0:{}", port);
    println!("🚀 汉字点阵提取微服务启动成功！监听：http://{}", addr);
    
    //println!("💾 验证码图片将保存到: {}/", save_dir);

    let cache: CaptchaCache<String, String> = CaptchaCache::builder()
        .max_capacity(10000)
        .time_to_live(Duration::from_secs(300))
        .build();

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/ch/extract", get(extract_ch_pixel))
        .route("/ch/extract/file", get(extract_ch_pixel_file))
        .route("/en/extract", get(extract_en_pixel))
        .route("/en/extract/file", get(extract_en_pixel_file))
        .route("/version", get(version_check))
        .route("/add", get(add))
        .layer(cors)
        .with_state(cache);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}