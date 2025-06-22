//
// Util for sniffing .m3u8 URLs in Firefox via proxy
//
// Usage:  run 'm3u8_sniff_proxy -i' first, and follow further instructions
//

use argh::FromArgs;
use http_mitm_proxy::{DefaultClient, MitmProxy};
use hyper::service::service_fn;
use moka::sync::Cache;
use rcgen::{
    BasicConstraints, CertificateParams, CertifiedKey, DistinguishedName, DnType, DnValue, IsCa,
    KeyUsagePurpose,
};

#[derive(FromArgs, Debug)]
/// m3u8_sniff_proxy sniffs .m3u8 URLs via proxy
struct Opt {
    /// listen address, default is 127.0.0.1:8080
    #[argh(option, default = "\"127.0.0.1:8080\".to_string()")]
    listen: String,

    /// init CA
    #[argh(switch, short = 'i')]
    init_ca: bool,
}

fn make_root_cert() -> CertifiedKey {
    let mut param = CertificateParams::default();
    let mut dn = DistinguishedName::new();
    dn.push(
        DnType::CommonName,
        DnValue::Utf8String("m3u8_sniff_proxy CA".to_string()),
    );
    param.distinguished_name = dn;
    param.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    param.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);

    let key_pair = rcgen::KeyPair::generate().unwrap();
    let cert = param.self_signed(&key_pair).unwrap();
    CertifiedKey { cert, key_pair }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let opt: Opt = argh::from_env();

    // generating root cert
    let root_cert = make_root_cert();
    let root_pem = root_cert.cert.pem();

    // displaying root cert
    if opt.init_ca {
        println!(
            "Import this PEM into Firefox (Settings -> Security -> Certificates -> View Certificates -> Import) manually as a trusted CA, or:
1. execute next:\n
CA=$(cat <<EOF\n{root_pem}EOF\n); echo ${{CA}} | \
find ~/.mozilla/firefox -maxdepth 2 -type f -name 'cert9.db' | while read db; do \
certutil -A -n m3u8_sniff_proxy -t 'TCu,Cu,Tu' -d \"sql:$(dirname $db)\"; \
done\n
2. set manual proxy in Firefox (Settings -> General -> Network Settings): HTTPS Proxy: 127.0.0.1, Port: 8080,
3. restart this util without CLI args,
4. open online movie site, and start playing movie,
5. done"
        );
    } else {
        // initializing proxy and client
        let proxy = MitmProxy::new(Some(root_cert), Some(Cache::new(128)));
        let client = DefaultClient::new();

        // building request handler
        let handler = service_fn(move |req| {
            let client = client.clone();
            async move {
                let uri_str = req.uri().to_string();
                if uri_str.contains(".m3u8") {
                    println!("found .m3u8: {}", uri_str);
                }
                let (res, _) = client.send_request(req).await?;
                Ok::<_, http_mitm_proxy::default_client::Error>(res)
            }
        });

        let parts: Vec<&str> = opt.listen.split(':').collect();
        let addr = if parts.len() == 2 {
            (parts[0].to_string(), parts[1].parse::<u16>()?)
        } else {
            anyhow::bail!(
                "invalid listen address '{}'; expected format host:port",
                opt.listen
            );
        };

        let server = proxy.bind(addr, handler).await?;
        println!("proxy is running on {}...", opt.listen);
        server.await;
    }

    Ok(())
}
