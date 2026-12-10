'use strict';

//
// api.js - the messenger and shared library of SmarterTV
//
// It is passive shared library of functions,
// can call nobody, only returns Promises
//

/**
 * Make GET request to SmarterTV server
 * @param {string} endpoint - API endpoint (e.g., '/config')
 * @returns {Promise<Object>}
 */
async function apiGet(endpoint) {
  const ipPort = await browser.storage.local.get({ castIP: '', castPort: '55025' });
  const url = `http://${ipPort.castIP}:${ipPort.castPort}${endpoint}`;
  console.log("apiPut: url:", url);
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
}

/**
 * Make PUT request to SmarterTV server
 * @param {string} endpoint - API endpoint
 * @returns {Promise<Object>}
 */
async function apiPut(endpoint) {
  // TODO: how to simplify below and do not double fetch from browser storage?
  const ipPort = await browser.storage.local.get({ castIP: '', castPort: '55025' });
  const url = `http://${ipPort.castIP}:${ipPort.castPort}${endpoint}`;
  console.log("apiPut: url:", url);
  try {
    const response = await fetch(url, { method: 'PUT' });
    if (!response.ok) {
      // TODO: how better to report error on `info` screen?
      throw new Error(`API error: ${response.status} ${response.statusText}`);
    }
    const text = await response.text();
    return text ? JSON.parse(text) : {};
  } catch (err) {
    console.error("API PUT request failed:", endpoint, err);
    throw err;
  }
}

/**
 * Get server configuration and cache it into browser's storage
 * @returns {Promise<import('./types.d.ts').Config>}
 */
async function getConfig() {
  const data = await browser.storage.local.get('config');
  if (data.config) {
    return data.config;
  }
  const config = await apiGet('/config');
  await browser.storage.local.set({ config });
  return config;
}

/**
 * Start playing a media URL
 * @param {string} url - video URL to play
 * @param {string} [fileName] - optional file name / title to display on TV screen
 * @returns {Promise<Object>}
 */
async function play(url, fileName) {
  const query = fileName ? `?file_name=${encodeURIComponent(fileName)}` : '';
  return apiPut(`/play/${encodeURIComponent(url)}${query}`);
}

/**
 * Pause or resume playback
 * @param {boolean} pause - true to pause, false to resume
 * @returns {Promise<Object>}
 */
async function pause(pause = true) {
  return apiPut(`/pause/${pause ? 1 : 0}`);
}

/**
 * Change volume by direction
 * @param {number} direction - 1 to increase (+10), 0 to decrease (-10)
 * @returns {Promise<Object>}
 */
async function volume(direction) {
  return apiPut(`/volume/${direction}`);
}

/**
 * Seek by direction
 * @param {number} direction - 1 to seek forward (+10s), 0 to seek backward (-10s)
 * @returns {Promise<Object>}
 */
async function seek(direction) {
  return apiPut(`/seek/${direction}`);
}

/**
 * Change channel by direction
 * @param {number} direction - 1 for next, 0 for prev
 * @returns {Promise<Object>}
 */
async function channel(direction) {
  return apiPut(`/channel/${direction}`);
}

/**
 * Change channel set by direction
 * @param {number} direction - 1 for next set, 0 for prev set
 * @returns {Promise<Object>}
 */
async function set(direction) {
  return apiPut(`/set/${direction}`);
}

async function discoverServer(port = 55025) {
  const stored = await browser.storage.local.get("subnetPrefix");
  if (stored.subnetPrefix) {
    const foundIp = await scanSubnet(stored.subnetPrefix, port);
    if (foundIp) return foundIp;
  }

  console.log("searching for SmarterTV on common local networks...");
  // TODO: can we do not hardcode these IPs below, but to get router's IP, and then scan its network?
  const commonSubnets = ["192.168.0", "192.168.1", "192.168.2", "192.168.10", "10.0.0"];

  for (const subnet of commonSubnets) {
    const foundIp = await scanSubnet(subnet, port);
    if (foundIp) {
      // remember found subnet
      await browser.storage.local.set({ subnetPrefix: subnet });
      return foundIp;
    }
  }

  // nothing found - so, user has to enter IP manually
  return null;
}

async function scanSubnet(baseIp, port) {
  // console.log(`scanning ${baseIp}.0/24...`);
  const promises = [];
  for (let i = 1; i <= 254; i++) {
    promises.push(scanIp(`${baseIp}.${i}`, port));
  }
  const results = await Promise.all(promises);
  return results.find(ip => ip !== null) || null;
}

async function scanIp(ip, port) {
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), 1500);
  try {
    await fetch(`http://${ip}:${port}/config`, {
      signal: controller.signal,
      mode: 'no-cors'
    });
    clearTimeout(timeout);
    return ip;
  } catch {
    clearTimeout(timeout);
    return null;
  }
}

/**
 * Download a media URL (HLS/m3u8)
 * @param {string} url - video URL to download
 * @param {string} [fileName] - optional file name (w/o extension)
 * @returns {Promise<Object>}
 */
async function download(url, fileName) {
  const query = fileName ? `?file_name=${encodeURIComponent(fileName)}` : '';
  return apiPut(`/download/${encodeURIComponent(url)}${query}`);
}

if (typeof window !== 'undefined') {
  window.SmarterTV = {
    getConfig, play, pause, volume, seek, channel, set, discoverServer, download,
  };
}

if (typeof module !== 'undefined' && module.exports) {
  module.exports = {
    getConfig, play, pause, volume, seek, channel, set, discoverServer, download,
  };
}
