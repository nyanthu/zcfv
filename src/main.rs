use actix_files::NamedFile;
use actix_web::cookie::Cookie;
use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, Result, web};
use serde::Deserialize;
use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use tera::{Context, Tera};

#[derive(Serialize)]
struct Connection {
    id: String,
    status: String,
    files: Option<Vec<String>>,
}

#[derive(Deserialize)]
struct FilePath {
    file: String,
    id: String,
}

async fn index(tmpl: web::Data<Tera>) -> impl Responder {
    let now = SystemTime::now();

    let timestamp = now
        .duration_since(UNIX_EPOCH)
        .map(|dur| dur.as_secs())
        .unwrap_or(0);

    let cookie = Cookie::build("device_id", format!("@id_{}", timestamp))
        .path("/")
        .http_only(true)
        .finish();

    let connection = Connection {
        id: format!("@id_{}", timestamp),
        status: "The Connection was successful and set id cookie.".to_string(),
        files: None,
    };

    let mut ctx = Context::new();
    ctx.insert("connection", &connection);

    let rendered = tmpl.render("index.html", &ctx).unwrap();

    HttpResponse::Ok()
        .cookie(cookie)
        .content_type("text/html")
        .body(rendered)
}

async fn page(req: HttpRequest, path: web::Path<String>, tmpl: web::Data<Tera>) -> impl Responder {
    let mut status: String = "".to_string();
    let id: String = path.clone(); /*req
    .cookie("device_id")
    .map(|c| c.value().to_string())
    .unwrap_or("@not_found".to_string())*/

    if req.cookie("device_id").is_none() {
        status = "The Connection was unsuccessful, no id cookie found.".to_string();
    } else if let Some(cookie) = req.cookie("device_id") {
        let path_id = path.into_inner();
        let cookie_id = cookie.value();

        if path_id == cookie_id {
            status = "Access granted.".to_string();
        } else {
            status = "The URL you accessed was not issued to you".to_string();
        }
    } else {
        status = "No id cookie found.".to_string();
    }

    let mut file_list: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir("tank/") {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    file_list.push(name.to_string());
                }
            }
        }
    }

    let connection = Connection {
        id,
        status,
        files: Some(file_list),
    };

    let mut ctx = Context::new();
    ctx.insert("connection", &connection);

    let rendered = tmpl.render("page.html", &ctx).unwrap();

    HttpResponse::Ok().content_type("text/html").body(rendered)
}

async fn files(req: HttpRequest, path: web::Path<FilePath>) -> Result<NamedFile> {
    let path = path.into_inner();

    let send_file = if let Some(cookie) = req.cookie("device_id") {
        if path.id == cookie.value() {
            println!("{}", path.file);
            path.file
        } else {
            "message.txt".to_string()
        }
    } else {
        "message.txt".to_string()
    };

    let filepath = PathBuf::from(format!("tank/{}", send_file));
    Ok(NamedFile::open(filepath)?)
}

async fn redirect_to_apple(tmpl: web::Data<Tera>) -> impl Responder {
    let ctx = Context::new();
    let rendered = tmpl.render("apple.html", &ctx).unwrap();
    HttpResponse::Ok().content_type("text/html").body(rendered)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let tera = Tera::new("assets/**/*").unwrap();

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(tera.clone()))
            .route("/", web::get().to(redirect_to_apple))
            .route("/penpineappleapplepen", web::get().to(index))
            .route("/{id}/page", web::get().to(page))
            .route("/files/{file}/{id}", web::get().to(files))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
