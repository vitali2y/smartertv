// cargo r --example discovery

use local_ip_address::local_ip;
use mdns_sd::{ServiceDaemon, ServiceInfo as MdnsServiceInfo};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    net::{SocketAddr, UdpSocket},
    time::Duration,
};
use warp::Filter;

#[derive(Serialize, Deserialize, Clone)]
struct ServiceData {
    service_name: String,
    ip_address: String,
    port: u16,
    version: String,
    capabilities: Vec<String>,
    device_id: String,
}

#[derive(Serialize)]
struct ApiResponse {
    status: String,
    message: String,
    data: Option<serde_json::Value>,
}

const SERVICE_PORT: u16 = 8081;
const BROADCAST_PORT: u16 = 8082;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("starting SmarterTV service...");

    // get local IP address
    let local_ip = local_ip().unwrap_or_else(|_| "127.0.0.1".parse().unwrap());
    let local_ip_str = local_ip.to_string();

    // create service info
    let service_info = ServiceData {
        service_name: "SmarterTV".to_string(),
        ip_address: local_ip_str.clone(),
        port: SERVICE_PORT,
        version: "1.0.0".to_string(),
        capabilities: vec![
            "remote_control".to_string(),
            "media_streaming".to_string(),
            "channel_management".to_string(),
        ],
        device_id: uuid::Uuid::new_v4().to_string(),
    };

    println!(
        "Service info: {}",
        serde_json::to_string_pretty(&service_info)?
    );

    // start mDNS service registration
    let mdns_service_info = service_info.clone();
    tokio::spawn(async move {
        if let Err(e) = start_mdns_service(mdns_service_info).await {
            eprintln!("mDNS service error: {}", e);
        }
    });

    // start UDP broadcast service
    let broadcast_service_info = service_info.clone();
    tokio::spawn(async move {
        if let Err(e) = start_udp_broadcast(broadcast_service_info).await {
            eprintln!("UDP broadcast error: {}", e);
        }
    });

    // start HTTP API server
    start_http_server(service_info).await;

    Ok(())
}

async fn start_mdns_service(service_info: ServiceData) -> Result<(), Box<dyn std::error::Error>> {
    println!("starting mDNS service registration...");

    let mdns = ServiceDaemon::new()?;

    // create service properties
    let mut properties = HashMap::new();
    properties.insert("version".to_string(), service_info.version);
    properties.insert("device_id".to_string(), service_info.device_id);
    properties.insert(
        "capabilities".to_string(),
        service_info.capabilities.join(","),
    );

    let service = MdnsServiceInfo::new(
        "_smartertv._tcp.local.",
        "SmarterTV Service",
        &format!("{}:{}", service_info.ip_address, service_info.port),
        &service_info.ip_address,
        SERVICE_PORT,
        Some(properties),
    )?;

    mdns.register(service)?;
    println!("mDNS service registered successfully");

    // keep the service running
    loop {
        tokio::time::sleep(Duration::from_secs(30)).await;
    }
}

async fn start_udp_broadcast(service_info: ServiceData) -> Result<(), Box<dyn std::error::Error>> {
    println!("starting UDP broadcast service...");

    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_broadcast(true)?;

    let broadcast_addr: SocketAddr = format!("255.255.255.255:{}", BROADCAST_PORT).parse()?;

    let service_json = serde_json::to_string(&service_info)?;

    loop {
        match socket.send_to(service_json.as_bytes(), broadcast_addr) {
            Ok(_) => println!("broadcast sent successfully"),
            Err(e) => eprintln!("failed to send broadcast: {}", e),
        }

        tokio::time::sleep(Duration::from_secs(5)).await;
    }
}

async fn start_http_server(service_info: ServiceData) {
    println!("starting HTTP API server on port {}...", SERVICE_PORT);

    let service_info_clone = service_info.clone();

    // API routes
    let info_route = warp::path("info").and(warp::get()).map(move || {
        let response = ApiResponse {
            status: "success".to_string(),
            message: "service information retrieved".to_string(),
            data: Some(serde_json::to_value(&service_info_clone).unwrap()),
        };
        warp::reply::json(&response)
    });

    let health_route = warp::path("health").and(warp::get()).map(|| {
        let response = ApiResponse {
            status: "success".to_string(),
            message: "service is healthy".to_string(),
            data: None,
        };
        warp::reply::json(&response)
    });

    let channels_route = warp::path("channels").and(warp::get()).map(|| {
        let channels = vec![
            serde_json::json!({"id": 1, "name": "BBC One", "number": "1"}),
            serde_json::json!({"id": 2, "name": "ITV", "number": "2"}),
            serde_json::json!({"id": 3, "name": "Channel 4", "number": "3"}),
        ];
        let response = ApiResponse {
            status: "success".to_string(),
            message: "Channels retrieved".to_string(),
            data: Some(serde_json::json!({"channels": channels})),
        };
        warp::reply::json(&response)
    });

    let control_route = warp::path("control")
        .and(warp::post())
        .and(warp::body::json())
        .map(|command: serde_json::Value| {
            println!("received control command: {}", command);
            let response = ApiResponse {
                status: "success".to_string(),
                message: "command executed".to_string(),
                data: Some(command),
            };
            warp::reply::json(&response)
        });

    // CORS: allow only local network origins
    let cors = warp::cors()
        .allow_origins(vec![
            "http://localhost:8081",
            "http://127.0.0.1:8081",
            "http://[::1]:8081",
        ])
        .allow_headers(vec!["content-type", "authorization"])
        .allow_methods(vec!["GET", "POST", "OPTIONS"])
        .allow_credentials(true);

    let routes = info_route
        .or(health_route)
        .or(channels_route)
        .or(control_route)
        .with(cors);

    println!(
        "SmarterTV API server running on http://{}:{}",
        service_info.ip_address, SERVICE_PORT
    );
    println!("Available endpoints:");
    println!("  GET  /info     - Service information");
    println!("  GET  /health   - Health check");
    println!("  GET  /channels - Available channels");
    println!("  POST /control  - Send control commands");

    warp::serve(routes).run(([0, 0, 0, 0], SERVICE_PORT)).await;
}
