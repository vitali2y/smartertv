"use strict"

// TODO: to convert to TypeScript (with further automatic TypeScript-to-JavaScript compilation by https://github.com/swc-project/swc upon file saving)

let ui = viui
window.ui = viui
window.API_VER = "v1"

import { Panel } from "./components/panel/panel"

const app = async () => {
  document.title = "SmarterTV"

  ui.root = {}
  ui.root.panel = new Panel()
  ui.root.panel.startApp()

  ui.doAppActive("panel")
}

document.addEventListener("DOMContentLoaded", app)
