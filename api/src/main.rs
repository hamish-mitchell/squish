use std::{collections::HashMap, env};

use anyhow::Result;
use axum::{Router, extract::Query, routing::post};
use dotenvy::dotenv;
use rand::RngExt;
use rusqlite::Connection;
use url::{ParseError, Url};

const ALIAS_MIN: u64 = 62u64.pow(7);
const ALIAS_MAX: u64 = 62u64.pow(8) - 1;

#[tokio::main]
async fn main() {
    dotenv().ok();
    let db = init_db().unwrap();

    let app = Router::new()
        .route("/api/shorten", post(api_shorten));

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3141").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn api_shorten(Query(params): Query<HashMap<String, String>>) -> String {
    let url = params.get("url");

    
}

fn init_db() -> Result<Connection> {
    let path = env::var("DATABASE_PATH").unwrap_or("./squish.db".to_string());
    let db = Connection::open(path)?;

    db.execute(
        "CREATE TABLE IF NOT EXISTS urls (
                id          INTEGER PRIMARY KEY,
                alias       TEXT NOT NULL UNIQUE,
                destination TEXT NOT NULL
            )",
        (),
    )?;

    Ok(db)
}

fn create_shorturl(url: &str, db: &Connection) -> Result<String> {
    let alias = generate_alias();
    // Maybe refactor this at some point, error is the success path.
    match get_destination(&alias, db) {
        Err(_) => {
            db.execute(
                "INSERT INTO urls (alias, destination) VALUES (?1, ?2)",
                (&alias, url),
            )?;
            Ok(alias)
        }
        _ => create_shorturl(url, db),
    }
}

fn normalize_url(raw_url: &str) -> Result<String> {
    let url = parse_url(raw_url)?;
    // [TODO]: better URL normalization
    Ok(url.into())
}

fn parse_url(raw_url: &str) -> Result<Url, ParseError> {
    let trimmed = raw_url.trim();

    if trimmed.contains("://") {
        Url::parse(trimmed)
    } else {
        Url::parse(&format!("https://{trimmed}"))
    }
}

fn get_destination(alias: &str, db: &Connection) -> Result<String> {
    let dest = db.query_one(
        "SELECT destination
               FROM urls
              WHERE alias = (?1)",
        (alias,),
        |r| r.get::<_, String>(0),
    )?;

    Ok(dest)
}

fn generate_alias() -> String {
    let seed = rand::rng().random_range(ALIAS_MIN..=ALIAS_MAX);
    base62::encode(seed)
}
