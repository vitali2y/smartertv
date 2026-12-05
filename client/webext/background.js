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
  urlPattern: 'index-v1-a1.m3u8',
  isActive: false,
  downloadMode: false  // track download mode
};

function isValidVideoUrl(testedUrl, ipWithPort, patternURL) {
  const ipWithPortRegex = new RegExp('\\b' + ipWithPort.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '\\b');
  const patternRegex = new RegExp(patternURL.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'));
  const hasIpWithPort = ipWithPortRegex.test(testedUrl);
  if (hasIpWithPort) return false;
  return patternRegex.test(testedUrl);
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
        // get tab title for file_name parameter
        browser.tabs.query({ active: true, currentWindow: true }).then(tabs => {
          let fileName = '';
          if (tabs[0] && tabs[0].title) {
            // sanitization: replacing spaces and non-alphanumeric with '-'
            fileName = tabs[0].title
              .trim()
              .replace(/[^a-zA-Z0-9а-яА-ЯёЁ]+/g, '-')  // replace non-alphanumeric (including Cyrillic) with '-'
              .replace(/^-+|-+$/g, '');  // trim leading/trailing dashes
          }
          const query = fileName ? `?file_name=${encodeURIComponent(fileName)}` : '';
          SmarterTV.download(details.url, fileName).catch(console.error);
        });
      } else {
        SmarterTV.play(details.url).catch(console.error);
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
      // TODO: how about to display next info on SmarterTV device screen:
      // tabs[0].title = "На вершине (2026)", tabs[0].favIconUrl = "...",
      // tabs[0].url = "https://kinobase.org/film/244146-na-vershine"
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
