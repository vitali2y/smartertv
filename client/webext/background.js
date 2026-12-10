'use strict';

//
// background.js - the brain of SmarterTV
//
// It's initialized immediately when the extension is installed/enabled,
// runs persistently on the background,
// handles long-lived tasks and background API calls,
// communicates with `panel.js` or `api.js` only via messaging
//

let settings = {
  castIP: '',
  castPort: '55025',
  urlPattern: 'index.m3u8,index-v1-a1.m3u8,index-v1-a3.m3u8',
  isActive: false,
  downloadMode: false  // track download mode
};

// TODO: or, just `.m3u8` suffix?
const escapeRegex = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

function isValidVideoUrl(testedUrl, ipWithPort, patternURL) {
  const ipWithPortRegex = new RegExp('\\b' + escapeRegex(ipWithPort) + '\\b');
  if (ipWithPortRegex.test(testedUrl)) return false;

  const patterns = patternURL
    .split(',')
    .map((p) => p.trim())
    .filter(Boolean);

  return patterns.some((p) => testedUrl.includes(p));
}

function intercept(details) {
  console.log("intercept: details:", details);
  if (!settings.isActive) return {};
  if (details.method === "GET" && isValidVideoUrl(details.url, `${settings.castIP}:${settings.castPort}`, settings.urlPattern)) {
    console.log('casting video URL:', details.url);
    if (typeof SmarterTV !== 'undefined') {
      // use download or play based on downloadMode setting
      const action = settings.downloadMode ? 'download' : 'play';
      
      if (settings.downloadMode) {
        // get raw tab title for file_name parameter (server-side will sanitize)
        browser.tabs.query({ active: true, currentWindow: true }).then(tabs => {
          let fileName = '';
          if (tabs[0] && tabs[0].title) {
            fileName = tabs[0].title.trim();
          }
          SmarterTV.download(details.url, fileName).catch(console.error);
        });
      } else {
        // get raw tab title for file_name parameter (server-side will use for display)
        browser.tabs.query({ active: true, currentWindow: true }).then(tabs => {
          let fileName = '';
          if (tabs[0] && tabs[0].title) {
            fileName = tabs[0].title.trim();
          }
          SmarterTV.play(details.url, fileName).catch(console.error);
        });
      }
      
      browser.webRequest.onBeforeRequest.removeListener(intercept);
    }
  }
  return {};
}

function startIntercepting() {
  browser.webRequest.onBeforeRequest.removeListener(intercept);
  browser.webRequest.onBeforeRequest.addListener(
    intercept,
    { urls: ['<all_urls>'] },
    ['blocking']
  );
  settings.isActive = true;
}

browser.runtime.onMessage.addListener((message, sender, sendResponse) => {
  console.log("onMessage:", message, sender, sendResponse);

  if (message.action === 'intercept') {
    // store downloadMode from panel
    settings.downloadMode = message.downloadMode || false;
    settings.castIP = message.castIP || settings.castIP;
    settings.castPort = message.castPort || settings.castPort;
    settings.urlPattern = message.urlPattern || settings.urlPattern;
    
    browser.tabs.query({ active: true, currentWindow: true }).then(tabs => {
      startIntercepting();
      console.log("tabs: title:", tabs[0].title, "url:", tabs[0].url);
    });
    return true;
  }
});

browser.browserAction.onClicked.addListener((tab) => {
  browser.tabs.executeScript(tab.id, { file: "panel/panel.js" });
});

browser.runtime.onInstalled.addListener(() => {
  SmarterTV.discoverServer().then(ip => {
    if (ip) {
      settings.castIP = ip;
      browser.storage.local.set({ castIP: ip });
    }
  });
});
