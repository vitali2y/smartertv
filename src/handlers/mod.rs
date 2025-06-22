use std::convert::Infallible;

pub async fn get_config() -> Result<impl warp::Reply, Infallible> {
    let config = [
        // Ukraine (Ukrainian)
        "https://streamvideol1.luxnet.ua/news24/livenews_720p/index.m3u8",
        "http://iptv.prosto.tv:7000/ch1/video.m3u8",
        "http://iptv.prosto.tv:7000/ch3/video.m3u8",
        "http://iptv.prosto.tv:7000/ch59/video.m3u8",
        "http://iptv.prosto.tv:7000/ch67/video.m3u8",
        "http://iptv.prosto.tv:7000/ch91/video.m3u8",
        "http://iptv.prosto.tv:7000/ch103/video.m3u8",
        "https://ext.cdn.nashnet.tv/228.0.0.71/index.m3u8",
        "https://ext.cdn.nashnet.tv/228.0.0.141/index.m3u8",
        "http://cdn10.live-tv.od.ua:8081/itvrv/abr/playlist.m3u8",
        "https://kie2.cdn.i-ua.tv/hlsme/iuatv.m3u8",
        "http://stream.ntktv.ua/s/ntk/ntk.m3u8",
        "https://streamvideol1.luxnet.ua/news24/smil:news24.stream.smil/playlist.m3u8",
        "http://live.m2.tv/hls3/stream.m3u8",
        "https://stream.ztv.zp.ua/hls/live.m3u8",
        "http://ftp.orbita.dn.ua/hls/orbita.m3u8",
        "http://91.194.79.46:8081/stream1/channel1/playlist.m3u8",
        "http://cdn10.live-tv.od.ua:8081/sk1zt/sk1zt-abr/playlist.m3u8",
        "https://avers.pp.ua/hls/efir.m3u8",
        "https://cdn10.live-tv.cloud/hrpl/hrpl-abr/playlist.m3u8",
        "https://stream.uagit.tv/gittv.m3u8",

        // Europe (English)
        // "https://d1cy85syyhvqz5.cloudfront.net/v1/master/7b67fbda7ab859400a821e9aa0deda20ab7ca3d2/aljazeeraLive/AJE/index.m3u8", // AlJazeeraEnglish.qa
        // "https://123tv-mx1.flex-cdn.net/index.m3u8", // 123tv.de
        // "https://stream.4fun.tv:8888/hls/4f_high/index.m3u8", // 4FunTV.pl
        // "https://585b674743bbb.streamlock.net/9050/9050/playlist.m3u8", // 7080TV.it
        // "https://video1.getstreamhosting.com:1936/8420/8420/playlist.m3u8", // A12TV.fr
        // "https://edge17.vedge.infomaniak.com/livecast/ik:africa24sport/manifest.m3u8", // Africa24English.fr
        ];

    // // TODO: get IP + port dynamically via SSDP, part of UPnP
    // let setup = ["https://192.168.1.138:8081"];
    // Ok(warp::reply::json(&[
    //     serde_json::to_string(&tv).unwrap(),
    //     serde_json::to_string(&setup).unwrap(),
    // ]))
    Ok(warp::reply::json(&config))
}
