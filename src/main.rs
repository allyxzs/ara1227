use ara1227::grafico::chart_svg;
use ara1227::json::parse_lines;
use ara1227::nucleo::{demo_lines, evaluate, summary_json, Summary};
use ara1227::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1227 — Painel de Produção Industrial (demo, 2026-12-17)",
        "es" => "ARA 1227 — Panel de Producción Industrial (demo, 2026-12-17)",
        _ => "ARA 1227 — Industrial Production Panel (demo, 2026-12-17)",
    };
    println!("{}", title);
    for p in &s.ranking {
        println!(
            "- {:<8} {:<10} OEE {:>5.1}% {:<11} A {:.1}% P {:.1}% Q {:.1}% produced {}/{} ({:.1}%) scrap {} downtime {}min bottleneck {} -> {}",
            p.line, p.shift, p.oee * 100.0, p.status,
            p.availability * 100.0, p.performance * 100.0, p.quality * 100.0,
            p.produced, p.target, p.attainment * 100.0, p.scrap, p.downtime_minutes,
            p.bottleneck, p.actions.join(", ")
        );
    }
    println!(
        "{} lines/shifts · mean OEE {:.1}% · produced {}/{} ({:.1}%) · scrap {} · downtime {}min · best {} · worst {}",
        s.count, s.mean_oee * 100.0, s.total_produced, s.total_target,
        s.attainment * 100.0, s.total_scrap, s.total_downtime, s.best, s.worst
    );
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:12270").expect("bind 127.0.0.1:12270");
    println!("ARA 1227 Industrial Production Panel at http://127.0.0.1:12270");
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
                "{\"ok\":true,\"agente\":\"ara1227\",\"porta\":12270}");
        } else if first.starts_with("GET /api/demo") {
            let s = evaluate(&demo_lines()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/panel") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_lines(body).and_then(|l| evaluate(&l)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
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
        "--version" | "version" => println!("ara1227 1.0.0"),
        "demo" => show(&evaluate(&demo_lines()).unwrap(), lang),
        "panel" | "painel" => {
            let path = args.get(1).expect("usage: ara1227 panel exemplo/linhas.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let lines = parse_lines(&raw).expect("parse lines");
            show(&evaluate(&lines).expect("evaluate"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_lines())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | panel <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
