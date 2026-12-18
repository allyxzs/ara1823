use ara1823::grafico::chart_svg;
use ara1823::json::parse_input;
use ara1823::nucleo::{analyze, demo_input, result_json, Result_};
use ara1823::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(r: &Result_, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1823 — Planejador de Barcos e Balsas (demo, 2026-12-18)",
        "es" => "ARA 1823 — Planificador de Barcos y Ferrys (demo, 2026-12-18)",
        _ => "ARA 1823 — Boat and Ferry Planner (demo, 2026-12-18)",
    };
    println!("{}", title);
    for row in &r.rows {
        println!("- {:<16} departs {:>5.0} deadline {:>5.0} slack {:>5.0} min arrival {:>5.0} fare {:>6.0} {}",
            row.name, row.depart_min, row.deadline_min, row.slack_min, row.arrival_min, row.fare, row.status);
    }
    println!("feasible={} best_arrival_min={:.0} min_fare={:.0} max_slack_min={:.0}",
        r.feasible, r.best_arrival_min, r.min_fare, r.max_slack_min);
    println!("verdict={} warnings={}", r.verdict,
        if r.warnings.is_empty() { "none".to_string() } else { r.warnings.join(",") });
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:18230").expect("bind 127.0.0.1:18230");
    println!("ARA 1823 Boat and Ferry Planner at http://127.0.0.1:18230");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1823\",\"porta\":18230}");
        } else if first.starts_with("GET /api/demo") {
            let r = analyze(&demo_input()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &result_json(&r));
        } else if first.starts_with("POST /api/plan") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_input(body).and_then(|i| analyze(&i)) {
                Ok(r) => respond(&mut stream, "200 OK", "application/json", &result_json(&r)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1823 1.0.0"),
        "demo" => show(&analyze(&demo_input()).unwrap(), lang),
        "plan" => {
            let path = args.get(1).expect("usage: ara1823 plan exemplo/travessias.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let input = parse_input(&raw).expect("parse input");
            show(&analyze(&input).expect("analyze"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | plan <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
