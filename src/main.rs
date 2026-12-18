use ara1819::grafico::grafico_svg;
use ara1819::json::{parse_hotels, result_json};
use ara1819::nucleo::{analyze, demo, Result_};
use ara1819::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

const PORT: u16 = 18190;

fn show(r: &Result_, lang: &str) {
    let title = match lang {
        "pt" => "Planejador de Estadia em Hotel",
        "es" => "Planificador de Estancia en Hotel",
        _ => "Hotel Stay Planner",
    };
    println!("ARA 1819 — {} (demo, 2026-12-18)", title);
    for c in &r.cards {
        let extra = if c.flags.is_empty() { String::new() } else { format!("  [{}]", c.flags.join(", ")) };
        println!("- {:<24} {}{}", c.name, c.score, extra);
    }
    println!("{} options · best: {} · average score {}", r.cards.len(), r.best, r.avg_score);
}

fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1");
    println!("ARA 1819 at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 65536];
            let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let mut parts = req.split_whitespace();
            let method = parts.next().unwrap_or("");
            let path = parts.next().unwrap_or("/");
            let (code, ctype, body) = if method == "GET" && path == "/" {
                ("200 OK", "text/html; charset=utf-8", PAGE.to_string())
            } else if method == "GET" && path == "/api/health" {
                ("200 OK", "application/json", format!("{{\"ok\":true,\"agente\":\"ara1819\",\"porta\":{}}}", PORT))
            } else if method == "GET" && path == "/api/demo" {
                ("200 OK", "application/json", result_json(&demo()))
            } else if method == "POST" && path == "/api/plan" {
                let payload = req.split("\r\n\r\n").nth(1).unwrap_or("");
                match parse_hotels(payload).and_then(|h| analyze(&h)) {
                    Ok(r) => ("200 OK", "application/json", result_json(&r)),
                    Err(e) => ("400 Bad Request", "application/json", format!("{{\"error\":\"{}\"}}", e)),
                }
            } else {
                ("404 Not Found", "application/json", "{\"error\":\"not found\"}".to_string())
            };
            let resp = format!("HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                code, ctype, body.len(), body);
            let _ = s.write_all(resp.as_bytes());
        }
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en".to_string();
    if let Some(i) = args.iter().position(|x| x == "--lang") {
        if i + 1 < args.len() { lang = args[i + 1].clone(); args.drain(i..=i + 1); }
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" => println!("ara1819 1.0.0"),
        "demo" => show(&demo(), &lang),
        "plan" => {
            let data = std::fs::read_to_string(&args[1]).expect("read example file");
            let hotels = parse_hotels(&data).expect("parse hotels");
            show(&analyze(&hotels).expect("analyze"), &lang);
        }
        "grafico" => {
            let svg = grafico_svg(&demo());
            if args.len() > 1 { std::fs::write(&args[1], svg).expect("write grafico"); }
            else { print!("{}", svg); }
        }
        "serve" => serve(),
        _ => {
            println!("usage: ara1819 [demo|plan FILE|grafico [FILE]|serve|--version] [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
