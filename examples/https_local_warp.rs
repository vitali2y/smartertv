// ➜  smartertv git:(main) ✗ ifconfig | grep inet | head -n 1             
//         inet 192.168.1.138  netmask 255.255.255.0  broadcast 192.168.1.255
// ➜  smartertv git:(main) ✗ openssl genpkey -algorithm RSA -out key.pem \
//     -pkeyopt rsa_keygen_bits:4096 && openssl req -x509 -new -key key.pem -days 365 -out cert.pem \
//     -subj "/CN=192.168.1.138" -addext "subjectAltName = IP:192.168.1.138"
// ....+...+.+..+...+.........++~...~
// ➜  smartertv git:(main) ✗ cargo r --example https_local_warp                     
// ~...~
//      Running `target/debug/examples/https_local_warp`
// running @ https://192.168.1.138:8081/ping ...


use warp::Filter;

#[tokio::main]
async fn main() {
    let ping = warp::path("ping").and(warp::get()).map(|| "pong");
    println!("running @ https://192.168.1.138:8081/ping ...");
    warp::serve(ping)
        .tls()
        .cert_path("./cert.pem")
        .key_path("./key.pem")
        .run(([192, 168, 1, 138], 8081))
        .await;
}
