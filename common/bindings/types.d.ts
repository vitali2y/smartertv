type Resolution = { width: number, height: number, };

type Config = { version: string, channels: Array<Array<[string, string]>>, channel_set_names: Array<string>, };

type NavigationParams = { 
/**
 * Channel navigation direction (1 = next channel, 0 = prev channel)
 */
direction: number | null, };

type SetParams = { 
/**
 * Channel set navigation direction (1 = next channel set, 0 = prev channel set)
 */
direction: number | null, };

type PauseParams = { 
/**
 * Pause state: 0 to pause, 1 to unpause
 */
pause: number | null, };

type PlayParams = { 
/**
 * Optional file name to display on the screen while playing
 */
file_name: string | null, };

type DownloadParams = { 
/**
 * Optional file name (w/o extension) for the downloaded video
 */
file_name: string | null, };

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

