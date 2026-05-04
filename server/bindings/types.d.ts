type Config = { version: string, 
/**
 * 2D array of channels: channels[set_index][channel_index]
 */
channels: Array<Array<string>>, 
/**
 * Names of the channel sets (e.g. ["local", "english", "nature"])
 */
channel_set_names: Array<string>, };

type NavigationParams = { 
/**
 * Navigation direction (1 = next channel, 0 = prev channel)
 */
direction: number | null, };

type SetParams = { 
/**
 * Set direction (1 = next set, 0 = prev set)
 */
direction: number | null, };

type PauseParams = { 
/**
 * Pause state: 0 to pause, 1 to unpause
 */
pause: number | null, };

type PlayParams = { 
/**
 * Media m3u8 URL to play
 */
url: string, };

type SeekParams = { 
/**
 * Seek direction (1 = +10s, 0 = -10s)
 */
seek: number | null, };

type VolumeParams = { 
/**
 * Volume direction (1 = +10, 0 = -10)
 */
volume: number | null, };

type Resolution = { width: number, height: number, };

