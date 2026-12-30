'use strict';

/**
 * panel_debug.js - debug version of panel.js for web app debugging,
 * replaces browser.storage with localStorage and mocks browser.runtime.sendMessage
 */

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

  // mock browser.storage with localStorage for debugging
  const mockStorage = {
    local: {
      get: async (defaults) => {
        const result = {};
        for (const key in defaults) {
          result[key] = localStorage.getItem(`smartertv_${key}`) || defaults[key];
        }
        return result;
      },
      set: async (items) => {
        for (const key in items) {
          localStorage.setItem(`smartertv_${key}`, items[key]);
        }
      },
      remove: async (keys) => {
        (Array.isArray(keys) ? keys : [keys]).forEach(k => localStorage.removeItem(`smartertv_${k}`));
      }
    }
  };

  let stored = await mockStorage.local.get({ castIP: '', castPort: '55025', urlPattern: 'index.m3u8,index-v1-a1.m3u8,index-v1-a3.m3u8' });

  // initializing screens
  const panelModel = {};
  window.panel = new Baza(panelModel, '#panel');

  const setupModel = {
    castIP: stored.castIP,
    castPort: stored.castPort,
    urlPattern: stored.urlPattern,
    activeSetupTab: 'setup', // default tab
    appVersion: '', // will be filled from config
    serverVersion: '', // server version from /config
    clientVersion: '{{VERSION}}', // client version from build
    buildMode: 'debug' // will be updated based on build type
  };
  window.setup = new Baza(setupModel, '#setup');

  const infoModel = { infoMsg: '' };
  window.info = new Baza(infoModel, '#info');

  // wiring
  panel.on('hidden', () => { console.log("panel toggled") });
  setup.on('hidden', () => { console.log("setup toggled") });
  info.on('hidden', () => { console.log("info toggled") });

  // tab switching logic
  setup.on('activeSetupTab', (value) => {
    // hide all tab panels first
    document.querySelectorAll('.tab-panel').forEach(panel => {
      panel.classList.add('hidden');
    });
    // show the selected tab panel
    const activeTab = document.querySelector(`.tab-panel[data-tab="${value}"]`);
    if (activeTab) {
      activeTab.classList.remove('hidden');
    }
    // update tab label active states
    document.querySelectorAll('.tab-label').forEach(label => {
      const radio = label.querySelector('input[type="radio"]');
      label.classList.toggle('active', radio && radio.value === value);
    });
  });

  const CONNECT_ERR = "Failed to connect - is your smartertv server running?";

  // try /config immediately, retry every second for up to 10 seconds
  // so that starting the server after opening the extension still updates the About tab
  let retries = 0;
  const tryConfig = async () => {
    // clear cached config so we always fetch fresh from server
    await mockStorage.local.remove('config');
    try {
      const config = await SmarterTV.getConfig();
      setup.model.serverVersion = config.version || 'unknown';
      // connected again: drop a stale failure message
      if (info.model.infoMsg === CONNECT_ERR) {
        info.model.infoMsg = '';
        if (!info.model.hidden) show('panel');
      }
    } catch (e) {
      console.warn("tryConfig failed:", e.message);
      if (e.message.startsWith('No server IP')) {
        // discovery still running - not a connection failure, don't burn retries
        setup.model.serverVersion = 'searching...';
        return;
      }
      if (retries++ < 10) {
        setTimeout(tryConfig, 1000);
      } else {
        setup.model.serverVersion = 'not connected';
        showMsg(CONNECT_ERR);
      }
    }
  };

  // discover (or re-verify) the server IP; non-blocking so scanning never
  // delays wiring the panel buttons below
  let discovering = false;
  const discover = async () => {
    if (discovering) return;
    discovering = true;
    const ipAtStart = setup.model.castIP;
    try {
      const foundIp = await SmarterTV.discoverServer(setup.model.castPort);
      // a manual Cast URL edit made while scanning wins over the scan result
      if (setup.model.castIP !== ipAtStart) return;
      if (foundIp) {
        setup.model.castIP = foundIp;
        await mockStorage.local.set({ castIP: foundIp });
        console.log("auto-discovered server IP:", foundIp);
        retries = 0;
        tryConfig();
      } else {
        setup.model.serverVersion = 'not connected';
        showMsg(CONNECT_ERR);
      }
    } catch (e) {
      console.error("auto-discovery failed:", e);
    } finally {
      discovering = false;
    }
  };
  discover();
  tryConfig();

  // re-arm when the popup regains focus/visibility (server may have been
  // started - or moved - while the panel stayed open)
  const rearm = () => {
    if (document.visibilityState !== 'visible') return;
    retries = 0;
    discover();
    tryConfig();
  };
  window.addEventListener('focus', rearm);
  document.addEventListener('visibilitychange', rearm);


  // actions: purely dumb remote commands
  const actions = {
    setup: () => show('setup'),

    // back from setup button
    setupBack: async () => {
      // persist edits: "back" must save Cast URL/Port/Pattern, not discard them
      await mockStorage.local.set({
        castIP: setup.model.castIP,
        castPort: setup.model.castPort,
        urlPattern: setup.model.urlPattern
      });

      show('panel');
      rearm();
    },

    // intercept/download button - debug version
    intercept: async () => {
      await mockStorage.local.set({
        castIP: setup.model.castIP,
        castPort: setup.model.castPort,
        urlPattern: setup.model.urlPattern
      });

      const isDownload = setup.model.downloadMode === true;
      showMsg(isDownload ? "Download mode is on - play video now!" : "Intercept mode is on - play video now!");

      console.log("DEBUG: Would send intercept message to background:", {
        action: 'intercept',
        downloadMode: isDownload,
        castIP: setup.model.castIP,
        castPort: setup.model.castPort,
        urlPattern: setup.model.urlPattern
      });
      // simulate success
      setTimeout(() => showMsg(isDownload ? "Download intercepted!" : "Intercept successful!"), 1000);
    },

    infoBack: () => show('panel'),

    // volume controls (1 = up, 0 = down)
    volumeUp: async () => {
      try {
        await SmarterTV.volume(1);
        showMsg("Volume up");
      }
      catch (e) { console.error(e); showMsg(e.message); }
    },
    volumeDown: async () => {
      try {
        await SmarterTV.volume(0);
        showMsg("Volume down");
      }
      catch (e) { console.error(e); showMsg(e.message); }
    },

    // OK button toggles pause server-side (no client state to desync)
    panelOk: async () => {
      try { await SmarterTV.togglePause(); }
      catch (e) { console.error(e); showMsg(e.message); }
    },

    // Up/Down buttons change channel (1 = next channel, 0 = prev channel)
    panelUp: async () => {
      try {
        await SmarterTV.channel(1);
        showMsg("Next channel");
      }
      catch (e) { console.error(e); showMsg(e.message); }
    },
    panelDown: async () => {
      try {
        await SmarterTV.channel(0);
        showMsg("Previous channel");
      }
      catch (e) { console.error(e); showMsg(e.message); }
    },

    // Left/Right buttons change channel set (1 = next set, 0 = prev set)
    panelLeft: async () => {
      try {
        await SmarterTV.set(0);
        showMsg("Previous channel set");
      }
      catch (e) { console.error(e); showMsg(e.message); }
    },
    panelRight: async () => {
      try {
        await SmarterTV.set(1);
        showMsg("Next channel set");
      }
      catch (e) { console.error(e); showMsg(e.message); }
    },
  };

  // delegate clicks
  document.addEventListener('click', e => {
    const btn = e.target.closest('[data-action]');
    if (btn && actions[btn.dataset.action]) {
      actions[btn.dataset.action]();
    }
  });

  // ensure only panel visible on load
  show('panel');

  console.log("SmarterTV Debug:", window.SmarterTV || "Not available");
};

document.addEventListener("DOMContentLoaded", app);
