/**
 * api_debug.js - debug version of api.js for web app debugging,
 * mocks all API endpoints and optionally proxies to real server
 */

const USE_PROXY = true; // set to true to proxy to real server
const PROXY_BASE_URL = 'http://192.168.10.10:55025';

/**
 * Mock GET request
 * @param {string} endpoint - API endpoint
 * @returns {Promise<Object>}
 */
async function apiGet(endpoint) {
  if (USE_PROXY) {
    // proxy to real server
    const url = `${PROXY_BASE_URL}${endpoint}`;
    console.log("apiGet (PROXY): url:", url);
    try {
      const response = await fetch(url.toString());
      if (!response.ok) {
        throw new Error(`API error: ${response.status} ${response.statusText}`);
      }
      const text = await response.text();
      return text ? JSON.parse(text) : {};
    } catch (err) {
      console.error("API GET request failed:", endpoint, err);
      throw err;
    }
  } else {
    // mock responses
    console.log("apiGet (MOCK): endpoint:", endpoint);
    switch (endpoint) {
      case '/config':
        return {
          version: '0.5.0-debug',
          channels: [[["http://example.com/video1.m3u8", "Test Channel 1"]]],
          channel_set_names: ["Test Set"]
        };
      default:
        return {};
    }
  }
}

/**
 * Mock PUT request
 * @param {string} endpoint - API endpoint
 * @returns {Promise<Object>}
 */
async function apiPut(endpoint) {
  if (USE_PROXY) {
    // proxy to real server
    const url = `${PROXY_BASE_URL}${endpoint}`;
    console.log("apiPut (PROXY): url:", url);
    try {
      const response = await fetch(url, { method: 'PUT' });
      if (!response.ok) {
        throw new Error(`API error: ${response.status} ${response.statusText}`);
      }
      const text = await response.text();
      return text ? JSON.parse(text) : {};
    } catch (err) {
      console.error("API PUT request failed:", endpoint, err);
      throw err;
    }
  } else {
    // mock responses - simulate success
    console.log("apiPut (MOCK): endpoint:", endpoint);
    return {};
  }
}

/**
 * Get server configuration (mocked)
 * @returns {Promise<Object>}
 */
async function getConfig() {
  if (USE_PROXY) {
    // proxy to real server
    console.log("getConfig (PROXY): fetching config");
    return apiGet('/config');
  } else {
    // try to get from localStorage first (for persistence)
    try {
      const cached = localStorage.getItem('smartertv_config');
      if (cached) {
        return JSON.parse(cached);
      }
    } catch (e) {
      console.warn("Could not read config from localStorage:", e);
    }
    
    // fetch mock config
    const config = await apiGet('/config');
    try {
      localStorage.setItem('smartertv_config', JSON.stringify(config));
    } catch (e) {
      console.warn("Could not cache config to localStorage:", e);
    }
    return config;
  }
}

/**
 * Start playing a media URL (mocked)
 * @param {string} url - video URL to play
 * @param {string} [fileName] - optional file name / title to display on TV screen
 * @returns {Promise<Object>}
 */
async function play(url, fileName) {
  if (USE_PROXY) {
    console.log("play (PROXY): url:", url, "fileName:", fileName);
    const query = fileName ? `?file_name=${encodeURIComponent(fileName)}` : '';
    return apiPut(`/play/${encodeURIComponent(url)}${query}`);
  } else {
    console.log("play (MOCK): url:", url, "fileName:", fileName);
    // simulate successful play
    return {};
  }
}

/**
 * Pause or resume playback (mocked)
 * @param {boolean} pause - true to pause, false to resume
 * @returns {Promise<Object>}
 */
async function pause(pause = true) {
  if (USE_PROXY) {
    console.log("pause (PROXY): pause:", pause);
    return apiPut(`/pause/${pause ? 1 : 0}`);
  } else {
    console.log("pause (MOCK): pause:", pause);
    return {};
  }
}

/**
 * Change volume by direction (mocked)
 * @param {number} direction - 1 to increase (+10), 0 to decrease (-10)
 * @returns {Promise<Object>}
 */
async function volume(direction) {
  if (USE_PROXY) {
    console.log("volume (PROXY): direction:", direction);
    return apiPut(`/volume/${direction}`);
  } else {
    console.log("volume (MOCK): direction:", direction);
    return {};
  }
}

/**
 * Seek by direction (mocked)
 * @param {number} direction - 1 to seek forward (+10s), 0 to seek backward (-10s)
 * @returns {Promise<Object>}
 */
async function seek(direction) {
  if (USE_PROXY) {
    console.log("seek (PROXY): direction:", direction);
    return apiPut(`/seek/${direction}`);
  } else {
    console.log("seek (MOCK): direction:", direction);
    return {};
  }
}

/**
 * Change channel by direction (mocked)
 * @param {number} direction - 1 for next, 0 for prev
 * @returns {Promise<Object>}
 */
async function channel(direction) {
  if (USE_PROXY) {
    console.log("channel (PROXY): direction:", direction);
    return apiPut(`/channel/${direction}`);
  } else {
    console.log("channel (MOCK): direction:", direction);
    return {};
  }
}

/**
 * Change channel set by direction (mocked)
 * @param {number} direction - 1 for next set, 0 for prev set
 * @returns {Promise<Object>}
 */
async function set(direction) {
  if (USE_PROXY) {
    console.log("set (PROXY): direction:", direction);
    return apiPut(`/set/${direction}`);
  } else {
    console.log("set (MOCK): direction:", direction);
    return {};
  }
}

/**
 * Discover server (mocked - always returns mock IP)
 * @param {number} port - port to scan
 * @returns {Promise<string|null>}
 */
async function discoverServer(port = 55025) {
  if (USE_PROXY) {
    console.log("discoverServer (PROXY): port:", port);
    // try to discover from proxy
    try {
      const response = await fetch(`${PROXY_BASE_URL}/config`, { method: 'GET' });
      if (response.ok) {
        return PROXY_BASE_URL.replace('http://', '').split(':')[0];
      }
    } catch (e) {
      console.warn("discoverServer proxy failed:", e);
    }
    return null;
  } else {
    console.log("discoverServer (MOCK): port:", port);
    // return a mock IP for debugging
    return '192.168.10.10';
  }
}

/**
 * Download a media URL (mocked)
 * @param {string} url - video URL to download
 * @param {string} [fileName] - optional file name (w/o extension)
 * @returns {Promise<Object>}
 */
async function download(url, fileName) {
  if (USE_PROXY) {
    console.log("download (PROXY): url:", url, "fileName:", fileName);
    const query = fileName ? `?file_name=${encodeURIComponent(fileName)}` : '';
    return apiPut(`/download/${encodeURIComponent(url)}${query}`);
  } else {
    console.log("download (MOCK): url:", url, "fileName:", fileName);
    return {};
  }
}

// Expose functions globally for use in panel_debug.js
if (typeof window !== 'undefined') {
  window.SmarterTV = {
    getConfig, play, pause, togglePause, volume, seek, channel, set, discoverServer, download,
  };
}

if (typeof module !== 'undefined' && module.exports) {
  module.exports = {
    getConfig, play, pause, togglePause, volume, seek, channel, set, discoverServer, download,
  };
}
