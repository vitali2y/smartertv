// Android Activity hosting VideoView, loading native lib, extracting sources.toml
// from assets, starting the Rust server, and implementing player/volume/toast
// methods invoked over JNI

package com.smartertv.app;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.res.Configuration;
import android.media.AudioManager;
import android.media.MediaPlayer;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Environment;
import android.os.SystemClock;
import android.util.Log;
import android.view.KeyEvent;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.widget.TextView;
import android.widget.Toast;
import android.widget.VideoView;

import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;

public class SmarterTVActivity extends Activity {

    private static final String TAG = "SmarterTV";
    private static final String KEY_VIDEO_URI = "video_uri";
    private static final String KEY_VIDEO_POS = "video_position";

    private VideoView videoView;
    private TextView overlayText;
    private Uri currentUri;
    private String currentTitle = "";
    private boolean serverStarted = false;
    private boolean mpvFallbackTried = false;
    private boolean mpvActive = false;
    private boolean resumed = false;

    static {
        System.loadLibrary("smartertv");
    }

    @SuppressWarnings("deprecation")
    private void applyFullscreenLegacy() {
        View decor = getWindow().getDecorView();
        decor.setSystemUiVisibility(
            View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY |
                View.SYSTEM_UI_FLAG_FULLSCREEN |
                View.SYSTEM_UI_FLAG_HIDE_NAVIGATION |
                View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN |
                View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION |
                View.SYSTEM_UI_FLAG_LAYOUT_STABLE
        );
    }

    private void applyFullscreen() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            if (getWindow().getInsetsController() != null) {
                getWindow()
                    .getInsetsController()
                    .hide(
                        WindowInsets.Type.statusBars() |
                            WindowInsets.Type.navigationBars()
                    );
                getWindow()
                    .getInsetsController()
                    .setSystemBarsBehavior(
                        WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
                    );
            }
        } else {
            applyFullscreenLegacy();
        }
    }

    // rotation lands here instead of destroying/recreating the Activity
    @Override
    public void onConfigurationChanged(Configuration newConfig) {
        super.onConfigurationChanged(newConfig);
        Log.d(TAG, "onConfigurationChanged: orientation=" + newConfig.orientation);
        // the layout is match_parent everywhere, so only the bars need re-hiding
        applyFullscreen();
    }

    @Override
    protected void onResume() {
        super.onResume();
        applyFullscreen();
        resumed = true;
        if (mpvActive) {
            // returning from the mpv fallback (e.g. Back): silence mpv and hand
            // playback back to VideoView. Keep mpvFallbackTried so a stream that
            // VideoView still cannot play does not bounce straight back to mpv.
            dispatchMediaKey(KeyEvent.KEYCODE_MEDIA_PAUSE);
            mpvActive = false;
        }
        if (videoView != null && videoView.isPlaying()) {
            videoView.resume();
        }
    }

    @Override
    protected void onPause() {
        super.onPause();
        resumed = false;
        if (videoView != null && videoView.isPlaying()) {
            videoView.suspend();
        }
    }

    // keeps playback if OS still recreates us (low-memory kill, locale change,
    // split-screen resize...)
    @Override
    protected void onSaveInstanceState(Bundle outState) {
        super.onSaveInstanceState(outState);
        if (currentUri != null) {
            outState.putString(KEY_VIDEO_URI, currentUri.toString());
            outState.putInt(KEY_VIDEO_POS, videoView != null ? videoView.getCurrentPosition() : 0);
        }
    }

    // JNI API
    public native void startServerNative(
        String sourcesPath,
        String listenAddr,
        String localDir,
        int port
    );

    public native void stopServerNative();

    // tell the Rust server this URL failed so channel navigation skips it
    public native void reportFailedUrlNative(String url);

    // player API
    public void playVideo(String url, String title) {
        runOnUiThread(() -> {
            try {
                Log.d(TAG, "playVideo: URL=" + url + ", title=" + title);
                currentTitle = title != null ? title : "";
                currentUri = Uri.parse(url);

                // mpv is the current player (VideoView failed earlier): hand the
                // new URL to the running mpv instance - it is singleTask and its
                // onNewIntent loads it; the hidden VideoView has no surface here
                // and would silently do nothing, so do not reset mpvActive
                if (mpvActive) {
                    playVideoMpv(url, title);
                    return;
                }

                mpvFallbackTried = false;

                if (videoView == null) {
                    Log.e(TAG, "playVideo: videoView is null");
                    showText("VideoView not available", 5000);
                    return;
                }

                videoView.setVideoURI(currentUri);
                videoView.start();

                Log.d(TAG, "playVideo: playback started for URL=" + url);
            } catch (IllegalArgumentException e) {
                Log.e(TAG, "playVideo: invalid URL format: " + url, e);
                showText("Invalid URL format", 5000);
                reportFailedUrl(url);
            } catch (Exception e) {
                String err = mapMediaPlayerError(e);
                Log.e(TAG, "playVideo: failed to play video: url=" + url + ", title=" + title + " => " + err, e);
                showText(err, 5000);
                reportFailedUrl(url);
            }
        });
    }

    private void playVideoMpv(String url, String title) {
        try {
            Intent intent = new Intent(Intent.ACTION_VIEW);
            intent.setDataAndType(Uri.parse(url), "video/*");
            intent.setClassName("is.xyz.mpv", "is.xyz.mpv.MPVActivity");
            intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK
                    | Intent.FLAG_ACTIVITY_SINGLE_TOP
                    | Intent.FLAG_ACTIVITY_CLEAR_TOP);
            if (title != null && !title.isEmpty()) {
                intent.putExtra(Intent.EXTRA_TITLE, title);
                intent.putExtra("title", title);
            }
            startActivity(intent);
            mpvActive = true;
            Log.d(TAG, "playVideoMpv: launched mpv for " + url);
        } catch (Exception e) {
            Log.e(TAG, "playVideoMpv: failed (is is.xyz.mpv installed?)", e);
            showText("Playback failed - install mpv-android (is.xyz.mpv) for this stream", 5000);
            reportFailedUrl(url);
        }
    }

    private void dispatchMediaKey(int keyCode) {
        AudioManager am = (AudioManager) getSystemService(Context.AUDIO_SERVICE);
        if (am == null) return;
        long t = SystemClock.uptimeMillis();
        am.dispatchMediaKeyEvent(new KeyEvent(t, t, KeyEvent.ACTION_DOWN, keyCode, 0));
        am.dispatchMediaKeyEvent(new KeyEvent(t, t, KeyEvent.ACTION_UP, keyCode, 0));
    }

    public void setPause(boolean pause) {
        runOnUiThread(() -> {
            try {
                if (mpvActive) {
                    // mpv-android exposes a MediaSession (onPause/onPlay); route keys to it
                    dispatchMediaKey(pause ? KeyEvent.KEYCODE_MEDIA_PAUSE : KeyEvent.KEYCODE_MEDIA_PLAY);
                    return;
                }
                if (videoView == null) {
                    Log.e(TAG, "setPause: videoView is null");
                    return;
                }
                if (pause) {
                    videoView.pause();
                } else {
                    videoView.start();
                }
            } catch (Exception e) {
                Log.e(TAG, "setPause: failed: ", e);
            }
        });
    }

    public void seekRelative(int seconds) {
        runOnUiThread(() -> {
            try {
                if (videoView == null) {
                    Log.e(TAG, "seekRelative: videoView is null");
                    return;
                }
                int pos = videoView.getCurrentPosition();
                int target = Math.max(0, pos + seconds * 1000);
                videoView.seekTo(target);
            } catch (Exception e) {
                Log.e(TAG, "seekRelative: failed: ", e);
            }
        });
    }

    public void setVolumePercent(int value) {
        runOnUiThread(() -> {
            AudioManager audio = (AudioManager) getSystemService(Context.AUDIO_SERVICE);
            if (audio == null) {
                Log.e(TAG, "setVolumePercent: AudioManager is null");
                return;
            }
            int stream = AudioManager.STREAM_MUSIC;
            int max = audio.getStreamMaxVolume(stream);
            int clamped = Math.max(0, Math.min(100, value));
            int androidVol = Math.round((clamped / 100.0f) * max);
            Log.d(TAG, "setVolumePercent value=" + clamped + ", mapped=" + androidVol + "/" + max);
            audio.setStreamVolume(stream, androidVol, 0);
        });
    }

    public void showText(final String text, final int durationMs) {
        runOnUiThread(() -> {
            Log.d(TAG, "showText text=" + text + ", durationMs=" + durationMs);

            // when backgrounded (mpv in front) the overlay is invisible: use a
            // Toast so feedback still reaches the user over the mpv window
            if (overlayText != null && resumed) {
                overlayText.setText(text);
                overlayText.setVisibility(View.VISIBLE);
                overlayText.removeCallbacks(hideOverlay);
                overlayText.postDelayed(hideOverlay, durationMs);
            } else {
                Toast.makeText(this, text, Toast.LENGTH_SHORT).show();
            }
        });
    }

    private final Runnable hideOverlay = () -> {
        if (overlayText != null) {
            overlayText.setVisibility(View.GONE);
        }
    };

    // activity life
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.main);

        applyFullscreen();

        videoView = findViewById(R.id.videoview);
        overlayText = findViewById(R.id.overlay_text);

        if (videoView == null) {
            Log.e(TAG, "onCreate: layout did not bind VideoView correctly");
        }

        // detailed MediaPlayer error logging with what/extra code mapping
        if (videoView != null) {
            videoView.setOnErrorListener((mp, what, extra) -> {
                String err = mapVideoViewError(what, extra);
                Log.e(TAG, "VideoView error what=" + what + ", extra=" + extra + ": " + err +
                    " (URL=" + (currentUri != null ? currentUri : "null") + ")");
                if (!mpvFallbackTried && currentUri != null) {
                    mpvFallbackTried = true;
                    showText("VideoView failed (" + err + "); trying mpv...", 3000);
                    try { videoView.stopPlayback(); } catch (Exception ignored) {}
                    playVideoMpv(currentUri.toString(), currentTitle);
                } else if (!mpvActive && isSourceError(what, extra) && currentUri != null) {
                    // source itself is unreachable (dead URL): record it so
                    // next/prev navigation skips it, like the desktop mpv observer
                    reportFailedUrl(currentUri.toString());
                    showText(err + "\n(ignored until server restart)", 5000);
                } else {
                    showText(err, 5000);
                }
                return true;
            });
        }

        startServerOnce();

        handleIntent(getIntent());

        // restore playback after OS-forced recreation
        if (savedInstanceState != null) {
            String uri = savedInstanceState.getString(KEY_VIDEO_URI);
            int pos = savedInstanceState.getInt(KEY_VIDEO_POS, 0);
            if (uri != null && videoView != null) {
                currentUri = Uri.parse(uri);
                videoView.setVideoURI(currentUri);
                videoView.seekTo(pos);
                videoView.start();
            }
        }
    }

    private void startServerOnce() {
        if (serverStarted) {
            Log.d(TAG, "startServerOnce: already started, skipping");
            return;
        }
        serverStarted = true;
        extractSourcesToml();
        String tomlOutputPath = getFilesDir().getAbsolutePath() + "/sources.toml";
        String localDir = resolveLocalDir();
        Log.d(TAG, "startServerOnce: localDir=" + localDir);
        startServerNative(tomlOutputPath, "0.0.0.0", localDir, 55025);
    }

    /**
     * Resolves default directory for local video files and downloads
     *
     * We deliberately use the app-specific external directory
     * (/sdcard/Android/data/com.smartertv.app/files/Movies) instead of the
     * shared /sdcard/Movies:
     *
     * - no runtime permission is needed - READ_EXTERNAL_STORAGE and
     *   WRITE_EXTERNAL_STORAGE are not declared and cannot be obtained
     *   without a permission prompt;
     * - scoped storage (API 29+) forbids direct native writes into shared
     *   volumes such as /sdcard/Movies, while the app-specific directory
     *   keeps working on every supported API level (21+);
     * - the directory is removed automatically when the app is uninstalled
     *
     * Falls back to internal storage when external storage is not mounted
     */
    private String resolveLocalDir() {
        File dir = null;
        if (Environment.MEDIA_MOUNTED.equals(Environment.getExternalStorageState())) {
            dir = getExternalFilesDir(Environment.DIRECTORY_MOVIES);
        }
        if (dir == null) {
            // external storage unavailable (removed/emulated): use internal one
            dir = new File(getFilesDir(), "Movies");
        }
        if (!dir.exists() && !dir.mkdirs()) {
            Log.w(TAG, "resolveLocalDir: failed to create " + dir.getAbsolutePath());
        }
        return dir.getAbsolutePath();
    }

    @Override
    protected void onDestroy() {
        serverStarted = false; // reset so next start re-registers JNI context with new Activity
        if (videoView != null) {
            videoView.stopPlayback();
            videoView = null;
        }
        stopServerNative();
        super.onDestroy();
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        handleIntent(intent);
    }

    private void handleIntent(Intent intent) {
        if (intent != null && Intent.ACTION_VIEW.equals(intent.getAction())) {
            Uri uri = intent.getData();
            if (uri != null && videoView != null) {
                Log.d(TAG, "handleIntent: playing URL in VideoView: " + uri);
                currentUri = uri;
                videoView.setVideoURI(uri);
                videoView.start();
            }
        }
    }

    private void extractSourcesToml() {
        try {
            String tomlOutputPath = getFilesDir().getAbsolutePath() + "/sources.toml";
            File tomlFile = new File(tomlOutputPath);
            if (!tomlFile.exists()) {
                InputStream isT = getAssets().open("sources.toml");
                FileOutputStream osT = new FileOutputStream(tomlFile);
                byte[] bufferT = new byte[1024];
                int lenT;
                while ((lenT = isT.read(bufferT)) != -1) {
                    osT.write(bufferT, 0, lenT);
                }
                osT.close();
                isT.close();
            }
        } catch (Exception e) {
            Log.e(TAG, "extractSourcesToml: failed to extract sources.toml asset: ", e);
        }
    }

    public int getVolumePercent() {
        AudioManager audio = (AudioManager) getSystemService(Context.AUDIO_SERVICE);
        if (audio == null) return 50;
        int stream = AudioManager.STREAM_MUSIC;
        int current = audio.getStreamVolume(stream);
        int max = audio.getStreamMaxVolume(stream);
        if (max <= 0) return 50;
        int percent = Math.round((current * 100.0f) / max);
        return percent;
    }

    public int getPosition() {
        if (videoView != null) {
            return videoView.getCurrentPosition();
        }
        return 0;
    }

    public void seekTo(int positionMs) {
        runOnUiThread(() -> {
            try {
                if (videoView == null) {
                    Log.e(TAG, "seekTo: videoView is null");
                    return;
                }
                videoView.seekTo(positionMs);
            } catch (Exception e) {
                Log.e(TAG, "seekTo: failed: ", e);
            }
        });
    }

    private void reportFailedUrl(String url) {
        if (url == null || url.isEmpty()) return;
        try {
            reportFailedUrlNative(url);
        } catch (Throwable t) {
            Log.e(TAG, "reportFailedUrl: native call failed", t);
        }
    }

    // network I/O failures mean the source is unreachable (dead URL), unlike
    // codec/format errors which the mpv fallback may still play successfully
    private static boolean isSourceError(int what, int extra) {
        return what == MediaPlayer.MEDIA_ERROR_IO
            || extra == MediaPlayer.MEDIA_ERROR_IO
            || extra == MediaPlayer.MEDIA_ERROR_TIMED_OUT;
    }

    /**
     * Maps MediaPlayer error codes to human-readable messages
     *
     * MediaPlayer.MEDIA_ERROR_UNKNOWN (what=1) with extra codes:
     *   -1004 (MEDIA_ERROR_IO): network I/O error (HTTP 403/404, TLS, token)
     *   -1007 (MEDIA_ERROR_MALFORMED): malformed stream
     *   -1010 (MEDIA_ERROR_UNSUPPORTED): unsupported format/codec
     *   -110  (MEDIA_ERROR_TIMED_OUT): network timeout
     */
    private static String mapVideoViewError(int what, int extra) {
        switch (what) {
            case MediaPlayer.MEDIA_ERROR_UNKNOWN: // 1
                switch (extra) {
                    case MediaPlayer.MEDIA_ERROR_IO:          // -1004
                        return "Network I/O error (HTTP 403/404, TLS, token?)";
                    case MediaPlayer.MEDIA_ERROR_MALFORMED:   // -1007
                        return "Malformed stream";
                    case MediaPlayer.MEDIA_ERROR_UNSUPPORTED: // -1010
                        return "Unsupported format or codec";
                    case MediaPlayer.MEDIA_ERROR_TIMED_OUT:   // -110
                        return "Network timeout";
                    default:
                        return "Unknown media error (extra=" + extra + ")";
                }
            case MediaPlayer.MEDIA_ERROR_SERVER_DIED: // 100
                return "Media server died";
            case MediaPlayer.MEDIA_ERROR_IO:          // -1004 (also delivered as 'what')
                return "Network I/O error (HTTP 403/404, TLS, token?)";
            case MediaPlayer.MEDIA_ERROR_MALFORMED:   // -1007
                return "Malformed stream";
            case MediaPlayer.MEDIA_ERROR_UNSUPPORTED: // -1010
                return "Unsupported format or codec";
            case MediaPlayer.MEDIA_ERROR_TIMED_OUT:   // -110
                return "Network timeout";
            default:
                return "MediaPlayer error (what=" + what + ", extra=" + extra + ")";
        }
    }

    /**
     * Maps a generic exception from playVideo to a human-readable message
     */
    private static String mapMediaPlayerError(Exception e) {
        String name = e.getClass().getSimpleName();
        String msg = e.getMessage() != null ? e.getMessage() : "";

        if (msg.contains("404") || msg.contains("403")) {
            return "Media source error (HTTP 403/404)";
        }
        if (msg.contains("timeout") || msg.contains("Timeout")) {
            return "Network timeout";
        }
        if (name.contains("Illegal") || msg.contains("format")) {
            return "Unsupported format or codec";
        }
        return "Playback error: " + name + (msg.isEmpty() ? "" : (" - " + msg));
    }
}
