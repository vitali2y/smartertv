// Basis parent object

export class Basis {

  // TODO: consider using #name and #anchor for a private field (ES2022+) instead of historical _name and _anchor
  // #name
  // #anchor

  constructor(state, mappings, cb) {
    // this.#name = this.kebabize(this.constructor.name)
    // this.#anchor = `el-${this.#name}`
    this._name = this.kebabize(this.constructor.name)
    this._anchor = `el-${this._name}`

    this.sorting = {}
    this.sorting.ordby = "id"
    this.sorting.orddir = false

    this.offset = 0

    this.state = state
    // mappings = this.initMappings(mappings[0], mappings[1])

    console.log("this:", this)
    ui.byId(this._anchor)
      .appendChild(simulacra(this.state, [ui.byId(`tmpl-${this._name}`), mappings]))

    // TODO: what for? can be used instead of startApp?
    cb && cb()
  }


  kebabize = (s) => s.replace(/[A-Z]+(?![a-z])|[A-Z]/g, ($, ofs) => (ofs ? "-" : "") + $.toLowerCase())


  // snakeize = (s) => s.replace(/[A-Z]+(?![a-z])|[A-Z]/g, ($, ofs) => (ofs ? "_" : "") + $.toLowerCase())


  getName() {
    return this._name
  }


  getAnchor() {
    return this._anchor
  }


  here(el) {
    return ui.byQuery(`#${this._anchor} .${el.className.split(" ")[0]}`)[0]
  }


  // TODO: to make doSearch(query) generic
  // TODO: to make cleanupFields() generic
  open() {
    console.log("open:", arguments)
    var id1 = 0
    var id2 = 0
    if (!ui.isUndef(arguments)) {
      if (!ui.isUndef(arguments[0]))
        id1 = arguments[0]
      if (!ui.isUndef(arguments[1]))
        id2 = arguments[1]
    }

    this.openAppPopup(id1, id2)
  }


  openAppPopup() {
    ui.openPopup(this._name)
  }


  doActive() {
    ui.doAppActive(this._name)
  }
}

Object.assign(Basis.prototype, viui)
