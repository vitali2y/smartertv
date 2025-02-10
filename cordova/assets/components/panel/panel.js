// "Panel" screen

import { Basis } from "../basis"

export class Panel extends Basis {

  constructor() {
    let state = { list: { up: 1, down: 2, left: 3, right: 4, ok: 5, vol_down: 6, vol_up: 7 } }

    let mappings = {
      list: [".container",
        {
          // buttons
          up: [".up", simulacra.bindEvents({
            click: (el, _path) => {
              el.preventDefault()
              this.tvIdx += 1
              if (that.tvIdx > that.content.tv.length - 1)
                that.tvIdx = 0
              that.fetchAsync(`https://192.168.1.138:8081/play?url=${that.content.tv[that.tvIdx]}`, console.log)
            }
          })],
          down: [".down", simulacra.bindEvents({
            click: (el, _path) => {
              el.preventDefault()
              that.tvIdx -= 1
              if (that.tvIdx < 0)
                that.tvIdx = that.content.tv.length - 1
              that.fetchAsync(`https://192.168.1.138:8081/play?url=${that.content.tv[that.tvIdx]}`, console.log)
            }
          })],
          left: [".left", simulacra.bindEvents({
            click: (el, _path) => {
              el.preventDefault()
            }
          })],
          right: [".right", simulacra.bindEvents({
            click: (el, _path) => {
              el.preventDefault()
            }
          })],
          ok: [".ok", simulacra.bindEvents({
            click: (el, _path) => {
              el.preventDefault()
              that.isMuted = !that.isMuted
              if (that.isMuted)
                that.fetchAsync("https://192.168.1.138:8081/play?pause=on", console.log)
              else
                that.fetchAsync("https://192.168.1.138:8081/play?pause=off", console.log)
            }
          })],
          vol_down: [".vol_down", simulacra.bindEvents({
            click: (el, _path) => {
              el.preventDefault()
              that.fetchAsync("https://192.168.1.138:8081/play?volume=0", console.log)
            }
          })],
          vol_up: [".vol_up", simulacra.bindEvents({
            click: (el, _path) => {
              el.preventDefault()
              that.fetchAsync("https://192.168.1.138:8081/play?volume=70", console.log)
            }
          })],
        }]
    }

    super(state, mappings)

    ui.registerApp(this.getName())

    let that = this

    this.content = { tv: [], movies: [] }

    this.tvIdx = 0
    this.isMuted = false
  }


  startApp() {
    let such = this

    function cb(listTv) {
      console.log("listTv:", listTv)
      such.content.tv = listTv
    }

    this.fetchAsync("https://192.168.1.138:8081/config", cb)
  }


  fetchAsync(url, cb) {
    fetch(url)
      .then(resp => resp.json())
      .then(data => cb && cb(data))
  }
}


Object.assign(Panel.prototype, viui)
