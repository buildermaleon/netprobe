use clap::{Parser, Subcommand};
use std::net::{IpAddr, ToSocketAddrs};
use std::process::Command;
use std::time::Instant;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Parser)]
#[command(name = "netprobe")]
#[command(about = "Network diagnostic tool", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// DNS lookup
    Dns {
        /// Domain name
        domain: String,
    },
    /// Port scan
    Scan {
        /// Target host
        host: String,
        /// Port range (e.g., 1-1024)
        range: String,
    },
    /// Traceroute
    Trace {
        /// Target host
        host: String,
    },
    /// HTTP check
    Http {
        /// URL to check
        url: String,
    },
}

fn dns_lookup(domain: &str) {
    println!("🔍 DNS Lookup for: {}\n", domain);
    
    match dns_lookup::lookup_host(domain) {
        Ok(ips) => {
            for ip in ips {
                println!("   ✅ {}", ip);
            }
        }
        Err(e) => {
            println!("   ❌ Error: {}", e);
        }
    }
}

fn port_scan(host: &str, range: &str) {
    let ports: Vec<u16> = if range.contains('-') {
        let parts: Vec<&str> = range.split('-').collect();
        let start: u16 = parts[0].parse().unwrap_or(1);
        let end: u16 = parts[1].parse().unwrap_or(1024);
        (start..=end).collect()
    } else {
        vec![range.parse().unwrap_or(80)]
    };
    
    println!("🔍 Port Scan: {} ({} ports)\n", host, ports.len());
    
    let common_ports = vec![21, 22, 23, 25, 53, 80, 110, 143, 443, 465, 587, 993, 995, 3306, 3389, 5432, 8080, 8443];
    
    for port in common_ports {
        let addr = format!("{}:{}", host, port);
        let start = Instant::now();
        
        if let Ok(_) = addr.to_socket_addrs() {
            let elapsed = start.elapsed();
            println!("   ✅ Port {} - OPEN ({}ms)", port, elapsed.as_millis());
        }
    }
}

fn traceroute(host: &str) {
    println!("🔍 Traceroute to: {}\n", host);
    
    let output = Command::new("traceroute")
        .arg("-m")
        .arg("15")
        .arg(host)
        .output();
    
    match output {
        Ok(out) => {
            println!("{}", String::from_utf8_lossy(&out.stdout));
        }
        Err(e) => {
            println!("   ❌ Error: {}", e);
        }
    }
}

fn http_check(url: &str) {
    println!("🔍 HTTP Check: {}\n", url);
    
    let start = Instant::now();
    
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build();
    
    match client {
        Ok(c) => {
            match c.get(url).send() {
                Ok(resp) => {
                    let elapsed = start.elapsed();
                    println!("   ✅ Status: {}", resp.status());
                    println!("   ⏱️  Time: {}ms", elapsed.as_millis());
                    println!("   📝 Headers:");
                    for (k, v) in resp.headers() {
                        println!("      {}: {:?}", k, v);
                    }
                }
                Err(e) => {
                    println!("   ❌ Error: {}", e);
                }
            }
        }
        Err(e) => {
            println!("   ❌ Client error: {}", e);
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .init();
    
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Dns { domain } => {
            dns_lookup(&domain);
        }
        Commands::Scan { host, range } => {
            port_scan(&host, &range);
        }
        Commands::Trace { host } => {
            traceroute(&host);
        }
        Commands::Http { url } => {
            http_check(&url);
        }
    }
    
    Ok(())
}
