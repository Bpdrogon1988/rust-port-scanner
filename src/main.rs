use clap::Parser;
use std::net::TcpStream;
use std::time::Duration;
use std::sync::mpsc::{self, Sender};
use threadpool::ThreadPool;

/// Simple concurrent TCP port scanner
#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    /// Target host (IP or hostname)
    target: String,

    /// Starting port
    #[arg(default_value_t = 1)]
    start_port: u16,

    /// Ending port
    #[arg(default_value_t = 1024)]
    end_port: u16,

    /// Number of threads
    #[arg(short, long, default_value_t = 50)]
    threads: usize,
}

fn scan_port(tx: Sender<u16>, host: &str, port: u16) {
    if let Ok(_) = TcpStream::connect_timeout(
        &format!("{}:{}", host, port).parse().unwrap(),
        Duration::from_secs(1),
    ) {
        tx.send(port).unwrap();
    }
}

fn main() {
    let args = Args::parse();
    let pool = ThreadPool::new(args.threads);
    let (tx, rx) = mpsc::channel();

    println!(
        "Scanning {} from port {} to {} using {} threads...",
        args.target, args.start_port, args.end_port, args.threads
    );

    for port in args.start_port..=args.end_port {
        let tx = tx.clone();
        let host = args.target.clone();
        pool.execute(move || {
            scan_port(tx, &host, port);
        });
    }

    drop(tx); // close sending end so rx ends when all threads are done

    for open_port in rx {
        println!("Port {} is OPEN", open_port);
    }

    println!("Scan complete!");
}

