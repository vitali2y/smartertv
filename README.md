```
                                                _|
  _|_|_|  _|_|_|  _|_|      _|_|_|  _|  _|_|  _|_|_|_|    _|_|    _|  _|_|
_|_|      _|    _|    _|  _|    _|  _|_|        _|      _|_|_|_|  _|_|
    _|_|  _|    _|    _|  _|    _|  _|          _|      _|        _|
_|_|_|    _|    _|    _|    _|_|_|  _|            _|_|    _|_|_|  _|
                                                          _|
                                                        _|_|_|_|  _|      _|
                                                          _|        _|  _|
SmarterTV                                                 _|        _|  _|
makes any non smart TV smarter                              _|_|      _|
```

<img src="server/assets/smartertv.svg" alt="SmarterTV logo" width="100"/>

*SmarterTV - Your TV, Smarter, for Less Than a Dinner!*

-----

Turn your old TV into a smart entertainment hub without monthly fees! With `SmarterTV`, all you
need is $50 Single Board Computer (SBC) with WiFi and $5 SD card. Simply burn the `SmarterTV` image,
install `SmarterTV` app, and start watching TV channels, movies (yes, you can download movies too!),
and more - totally free!

Alternative, just install `smartertv.apk` on your Android Smart TV device!

    ✔ No subscriptions, no hidden fees
    ✔ Works with any HDMI TV, even older models
    ✔ Works on SBC, server, laptop, desktop, Android Smart TV, tablet or even smartphone
    ✔ Easy setup in minutes

*`SmarterTV` - Smart Streaming, No Extra Costs!*


- [Architecture](#architecture)
  - [Server](#server)
  - [Client](#client)
- [Installation](#installation)
  - [Server](#server-1)
  - [Client](#client-1)
- [Usage](#usage)
  - [Server](#server-2)
  - [Client](#client-2)
- [Screenshots](#screenshots)


### Architecture
`SmarterTV` contains two parts:
 * `SmarterTV` `Engine` (server), and
 * `SmarterTV` `Control Panel` (client).


#### Server
Rust-based `SmarterTV` `Engine` can be installed and running on any device inside your local home network:
on SBC, server, laptop, desktop, Android Smart TV, tablet or even smartphone.


#### Client
`SmarterTV Control Panel` is an ordinary Firefox extension (why browser extension? because you can play movie
(or save it locally for further playing) from visited video streaming site directly by `SmarterTV` `Engine`,
connected to monitor or running on your Smart TV device). Think about it as a `SmarterTV` remote control.
Upon startup `Control Panel` automatically recognizes where (which IP) `SmarterTV` `Engine` is running on.


### Installation

#### Server
 1. Download the latest binary for Linux (`smartertv-linux-x86_64` for ordinary Linux by default,
`smartertv-linux-aarch64` is binary for Raspberry Pi 4; more builds for different SBCs are coming)
from [Releases](https://github.com/vitali2y/smartertv/releases), or build from sources as below:
```shell
git clone https://github.com/vitali2y/smartertv.git && \
  cd smartertv && \
  cargo b --release && \
  strip target/release/smartertv && \
  mv target/release/smartertv ~/.cargo/bin/ &&
  cargo r --example gen_ts --release
```
***IMPORTANT:***
 * standard `mpv` video player have to be installed and available on `$PATH`,
 * `android-ndk-r21e-linux-x86_64.zip` is used for cross-compilation for Android Smart TV.
 2. Building `Smarter TV` Android app (`server/android/target/smartertv.apk`):
```shell
cd server && ./android/build.sh && cd -
```
 3. Installing `smartertv.apk` on Android device (click on installed `Smarter TV` icon
after installation):
```shell
adb devices  # check list of attached devices, e. g. 192.168.10.133
adb connect 192.168.10.133   # connect to your Android Smart TV
adb -s 192.168.10.133 install -t -r smartertv.apk
adb -s 192.168.10.133 logcat -s smartertv SmarterTV  # checking logs on device
```

*Note for older Android TVs*: if the built-in `VideoView/MediaPlayer` cannot play an
intercepted stream (typically TLS trust failures on Android 5.x, or unsupported HLS),
`SmarterTV` automatically falls back to [mpv-android (is.xyz.mpv)](https://f-droid.org/packages/is.xyz.mpv/)
through an ACTION_VIEW Intent. In such case install a recent `mpv-android` build that
still supports your API level (e.g. I've installed
`is.xyz.mpv_2026-04-25-release-1046_minAPI21(armeabi-v7a)(nodpi)_apkmirror.com.apk`
(minAPI 21) from [here](https://www.apkmirror.com/apk/prismriver-media/mpv-android/mpv-android-2026-04-25-release-release/mpv-android-2026-04-25-release-2-android-apk-download/)
on my `Philips 40PFT6510/12` Android 2015 TV set running *Android TV 5 Lollipop* on MediaTek MT5593) -
so its bundled CA bundle trusts modern certificates; the newest GitHub release requires
Android 6+. Such fallback streams are controlled with the TV remote (pause/seek),
while volume still works from `Control Panel` because it adjusts the system audio stream.


#### Client

Download [SmarterTV Firefox extension](https://addons.mozilla.org/addon/smartertv/)
(AKA `SmarterTV Control Panel`) from official Mozilla Firefox Add-ons site and
install it on your desktop's or Android's Firefox, or build from sources as below:

```shell
cd client/webext && ./build.sh && cd -
```


### Usage

#### Server

```shell
smartertv \
  --addr $(/sbin/ip addr | grep 'state UP' -A2 | tail -n1 | awk '{print $2}' | cut -f1 -d'/') \
  --local ~/Videos/
```

All three flags `--channels`, `--cover`, and `--addr` are **optional**:
 * If `--channels` is omitted, the binary uses the **embedded** `sources.toml`,
 * If `--cover` is omitted, the binary uses the **embedded** cover image (`assets/smartertv_512.png`),
 * If `--addr` is omitted, the program attempts to auto‑detect the primary IPv4 address on the
host (Linux/SBC). On Android it falls back to `127.0.0.1`; the Android app can still pass an
explicit address if needed.
Add prefixed `RUST_LOG=debug` variable for debugging and watching logs.

You may still override any of these defaults by supplying the corresponding flag, e.g.:

```shell
RUST_LOG=debug smartertv \
  --channels ./my_channels.toml \
  --cover ./my_cover.png \
  --addr 192.168.1.42 \
  --port 8082 \
  --local .
```

The `--local` flag specifies the directory where intercepted videos, plus other local videos,
are stored.


#### Client

Your installed SmarterTV Firefox extension (`SmarterTV Control Panel`) is a remote control
for preliminary installed and running `smartertv` server (do not forget to double check
and change, if required, the IP address of your `smartertv` server: "Setup" -> "Cast URL").

 1. Start watching already predefined channels under `local` (Ukrainian) and `english` channel sets
(both lists can be updated or expanded, and new channel sets with their own channels can also be added)
right after installing of *SmarterTV* Firefox extension,
 1. In order to watch movies with `SmarterTV` app just go to some video streaming site, open any
interesting video, then on Firefox: click *⋮* ("three dots") menu -> *Extensions* -> *SmarterTV*,
 1. On opened *SmarterTV* panel: click top "two arrows" (Setup) icon -> right "*Intercept*" icon
(if you wish to download movie then just check "Download" checkbox too), go back from *SmarterTV*
extension back to online site,
 1. On online site start playing video, and enjoy watching intercepted video already directly on
HDMI monitor connected to your *SmarterTV* server, or just your Smart TV device (or check
downloaded video after some time).


### Screenshots

| ![Firefox extension](client/webext/screenshots/ff_extension.jpg) | ![Main screen](client/webext/screenshots/main.png) | ![Setup screen](client/webext/screenshots/setup-setup.png) | ![Setup screen](client/webext/screenshots/setup-version.png) |
|:---:|:---:|:---:|:---:|
| **Firefox extension** | **Main screen** | **Setup screen (setup tab)** | **Setup screen (version tab)** |


> [!NOTE]
> *Rust* 🦀 is inside!
