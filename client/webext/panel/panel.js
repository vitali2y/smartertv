'use strict';

//
// panel.js - the UI of SmarterTV
//
// It's initialized every time the user clicks the extension icon to open the popup,
// it's destroyed the moment the popup closes,
// it can call `api.js` directly because both are loaded into the same popup HTML context
// via `<script>` tags,
// can calls `background.js` via messaging only
//

const app = async () => {

  // screen switcher
  const show = (id) => {
    panel.model.hidden = id !== 'panel';
    setup.model.hidden = id !== 'setup';
    info.model.hidden = id !== 'info';
  };

  // to show message on info screen
  const showMsg = (message) => {
    // TODO: how about to display error in red and ordinary notification message in black by default?
    info.model.infoMsg = message;
    show('info');
  };

  let stored = await browser.storage.local.get({ castIP: '', castPort: '55025', urlPattern: 'index-v1-a1.m3u8' });

  // initializing screens
  const panelModel = {};
  window.panel = new Baza(panelModel, '#panel');

  const setupModel = {
    castIP: stored.castIP,
    castPort: stored.castPort,
    urlPattern: stored.urlPattern,
  };
  window.setup = new Baza(setupModel, '#setup');

  const infoModel = { infoMsg: '' };
  window.info = new Baza(infoModel, '#info');

  // wiring
  panel.on('hidden', () => { console.log("panel toggled") });
  setup.on('hidden', () => { console.log("setup toggled") });
  info.on('hidden', () => { console.log("info toggled") });

  SmarterTV.getConfig().catch(console.error);

  let pauseStatus = false;

  // actions: purely dumb remote commands
  const actions = {
    setup: () => show('setup'),

    // Back from setup button
    setupBack: async () => {
      await browser.storage.local.set({
        castIP: setup.model.castIP,
        castPort: setup.model.castPort,
        urlPattern: setup.model.urlPattern
      });
      show('panel');
    },

    // Intercept button
    intercept: async () => {
      showMsg("Intercepting - play video now!");

      browser.runtime.sendMessage({
        action: 'intercept',
        castIP: setup.model.castIP,
        castPort: setup.model.castPort,
        urlPattern: setup.model.urlPattern
      });
    },

    infoBack: () => show('panel'),

    // Volume controls (1 = up, 0 = down)
    volumeUp: async () => {
      try { await SmarterTV.volume(1); }
      catch (e) { console.error(e); showMsg(e.message); }
    },
    volumeDown: async () => {
      try { await SmarterTV.volume(0); }
      catch (e) { console.error(e); showMsg(e.message); }
    },

    // OK button toggles pause (1 = unpause, 0 = pause)
    panelOk: async () => {
      try {
        await SmarterTV.pause(pauseStatus);
        pauseStatus = !pauseStatus;
      }
      catch (e) { console.error(e); showMsg(e.message); }
    },

    // Up/Down buttons change channel (1 = next channel, 0 = prev channel)
    panelUp: async () => {
      try { await SmarterTV.channel(1); }
      catch (e) { console.error(e); showMsg(e.message); }
    },
    panelDown: async () => {
      try { await SmarterTV.channel(0); }
      catch (e) { console.error(e); showMsg(e.message); }
    },

    // Left/Right buttons change channel set (1 = next set, 0 = prev set)
    panelLeft: async () => {
      try { await SmarterTV.set(0); }
      catch (e) { console.error(e); showMsg(e.message); }
    },
    panelRight: async () => {
      try { await SmarterTV.set(1); }
      catch (e) { console.error(e); showMsg(e.message); }
    },
  };

  // delegate clicks
  document.addEventListener('click', e => {
    const act = e.target.dataset.action;
    if (actions[act]) {
      actions[act]();
    }
  });

  // ensure only panel visible on load
  show('panel');

  console.log("SmarterTV:", SmarterTV)
};

document.addEventListener("DOMContentLoaded", app);
