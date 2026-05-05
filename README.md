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


![SmarterTV logo](server/assets/smartertv_128.png "SmarterTV logo") *SmarterTV - Your TV, Smarter, for Less Than a Dinner!*

-----

Turn your old TV into a smart entertainment hub without monthly fees! With `SmarterTV`, all you need is $50 Single Board Computer (SBC) with WiFi and $5 SD card. Simply burn the `SmarterTV` image, install `SmarterTV` Android app, and start watching TV channels, movies, and more - totally free!

    ✔ No subscriptions, no hidden fees
    ✔ Works with any HDMI TV, even older models
    ✔ Easy setup in minutes

*`SmarterTV` - Smart Streaming, No Extra Costs!*


### Installation
#### Server
1. Download the latest binary for Linux (more builds for different SBCs are coming) from [Releases](https://github.com/vitali2y/smartertv/releases), or build from sources as below:

```shell
git clone https://github.com/vitali2y/smartertv.git && \
  cd smartertv && cargo b --release
```
***IMPORTANT:*** standard `mpv` video player have to be installed and available on `$PATH`.

#### Client

1. Download [SmarterTV Firefox extension](https://addons.mozilla.org/addon/smartertv/) from official Mozilla Firefox Add-ons site and install it on your desktop's or Android's Firefox, or build from sources as below:

```shell
cd client/webext && ./build.sh && cd -
```

### Usage
#### Server

```shell
RUST_LOG=debug cargo r -- --channels ./sources.toml \
  --cover ./assets/smartertv_512.png \
  --addr $(/sbin/ip addr | grep 'state UP' -A2 | tail -n1 | \
  awk '{print $2}' | cut -f1  -d'/') --port 55025
```

#### Client

 1. Start watching already predefined channels under `local` (Ukrainian) and `english` channel sets (both lists can be updated or expanded, and new channel sets with their own channels can also be added) right after installing of *SmarterTV* Firefox extension,
 1. In order to watch movies go to some video streaming site, open any interesting video, then on Firefox: click *⋮* ("three dots") menu -> *Extensions* -> *SmarterTV*,
 1. On opened *SmarterTV* panel: click top "*Setup*" icon -> right "*Intercept*" icon, back from *SmarterTV* extension to online site,
 1. On online site start playing video, and enjoy watching it already directly on HDMI monitor connected to your *SmarterTV* server.


### Screenshots

| ![Main screen](client/webext/screenshots/v0.4.0/main.png) | ![Setup screen](client/webext/screenshots/v0.4.0/setup.png) | ![Firefox extension](client/webext/screenshots/v0.4.0/ff_extension.jpg) |
|:---:|:---:|:---:|
| **Main screen** | **Setup screen** | **Firefox extension** |

> [!NOTE]
> *Rust* 🦀 is inside!
