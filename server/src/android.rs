// JNI bridge and async wrappers calling Java Activity methods

use anyhow::Result;
use jni::{
    JNIEnv, JavaVM,
    objects::{GlobalRef, JObject, JString, JValue},
    sys::{jboolean, jint},
};
use log::{debug, error};
use once_cell::sync::{Lazy, OnceCell};
use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
};

use crate::CliArgs;

// JavaVM is process-wide and never changes, so store it once
static JAVA_VM: OnceCell<JavaVM> = OnceCell::new();

// Activity's GlobalRef can be replaced when Activity is recreated
static ACTIVITY_REF: Lazy<Mutex<Option<GlobalRef>>> = Lazy::new(|| Mutex::new(None));

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "system" fn Java_com_smartertv_app_SmarterTVActivity_startServerNative(
    mut env: JNIEnv,
    this: JObject,
    channels_path_arg: JString,
    listen_addr_arg: JString,
    local_dir_arg: JString,
    port: jint,
) {
    let _ = (|| {
        #[cfg(target_os = "android")]
        {
            android_logger::init_once(
                android_logger::Config::default()
                    .with_max_level(log::LevelFilter::Debug)
                    .with_tag("smartertv"),
            );
        }
    })();

    debug!("JNI startServerNative called");

    let vm = match env.get_java_vm() {
        Ok(vm) => vm,
        Err(e) => {
            error!("failed to get JavaVM: {:?}", e);
            return;
        }
    };

    let activity_ref = match env.new_global_ref(this) {
        Ok(r) => r,
        Err(e) => {
            error!("failed to create GlobalRef for activity: {:?}", e);
            return;
        }
    };

    // store the JavaVM once (it never changes on the same process)
    let _ = JAVA_VM.set(vm);

    // store/replace the Activity's GlobalRef
    let mut ctx = ACTIVITY_REF.lock().unwrap();
    // release old GlobalRef if present (to avoid leaking the destroyed Activity)
    if let Some(old_ref) = ctx.take() {
        drop(old_ref);
    }
    *ctx = Some(activity_ref);

    let channels_str: String = match env.get_string(&channels_path_arg) {
        Ok(s) => s.into(),
        Err(e) => {
            error!("failed to read channels_path_arg: {:?}", e);
            return;
        }
    };

    let addr_str: String = match env.get_string(&listen_addr_arg) {
        Ok(s) => s.into(),
        Err(e) => {
            error!("failed to read listen_addr_arg: {:?}", e);
            return;
        }
    };

    let local_dir_str: String = match env.get_string(&local_dir_arg) {
        Ok(s) => s.into(),
        Err(e) => {
            error!("failed to read local_dir_arg: {:?}", e);
            return;
        }
    };

    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().expect("failed to create Tokio runtime");
        rt.block_on(async move {
            crate::run_server(CliArgs {
                version: false,
                addr: Some(addr_str),
                port: port as u16,
                channels: Some(channels_str),
                cover: Some("dummy".to_string()),
                socket: "dummy".into(),
                local: local_dir_str,
            })
            .await;
        });
    });
}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "system" fn Java_com_smartertv_app_SmarterTVActivity_stopServerNative(
    _env: JNIEnv,
    _this: JObject,
) {
    debug!("JNI stopServerNative called");
    let mut ctx = ACTIVITY_REF.lock().unwrap();
    *ctx = None; // Clear the stale context so the next start can register fresh
}

// failed_urls of the running server, registered at startup so the JNI
// failure reporter (called from Java on VideoView errors) can record dead
// URLs without needing the tokio runtime or the AppState lock
static FAILED_URLS: Lazy<Mutex<Option<Arc<Mutex<HashSet<String>>>>>> =
    Lazy::new(|| Mutex::new(None));

pub fn register_failed_urls(urls: Arc<Mutex<HashSet<String>>>) {
    *FAILED_URLS.lock().unwrap() = Some(urls);
}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "system" fn Java_com_smartertv_app_SmarterTVActivity_reportFailedUrlNative(
    mut env: JNIEnv,
    _this: JObject,
    url: JString,
) {
    let url: String = match env.get_string(&url) {
        Ok(s) => s.into(),
        Err(e) => {
            error!("reportFailedUrlNative: failed to read url: {:?}", e);
            return;
        }
    };
    let failed = FAILED_URLS.lock().unwrap().clone();
    match failed {
        Some(failed) => {
            failed.lock().unwrap().insert(url.clone());
            error!("added {url} to failed URLs - ignored until restart");
        }
        None => debug!("reportFailedUrlNative: server not started yet, ignoring {url}"),
    }
}

// calls Java method on the Activity with contextual error logging
// (wraps jni::JNIEnv::call_method so that failures include the method name
// for easier debugging when the Activity has been destroyed)
fn call_java_method(
    env: &mut JNIEnv,
    activity: &JObject,
    method_name: &str,
    signature: &str,
    args: &[JValue],
) -> anyhow::Result<()> {
    env.call_method(activity, method_name, signature, args)
        .map_err(|e| anyhow::anyhow!("JNI call to {method_name} failed: {e:?}"))?;
    Ok(())
}

// run a closure with JNIEnv for current thread and the Activity's GlobalRef
// (this avoids lifetime issues since JNIEnv borrows from AttachGuard which borrows from JavaVM)
fn with_jni_activity<F, R>(f: F) -> anyhow::Result<R>
where
    F: FnOnce(&mut JNIEnv, &JObject) -> anyhow::Result<R>,
{
    let vm = JAVA_VM
        .get()
        .ok_or_else(|| anyhow::anyhow!("JNI Context not initialized: JavaVM not set"))?;
    let mut env = vm.attach_current_thread()?;
    let activity_ref = ACTIVITY_REF
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| anyhow::anyhow!("Activity reference not set"))?;
    f(&mut env, activity_ref.as_obj())
}

pub async fn am_start_url(url: &str) -> anyhow::Result<()> {
    am_start_url_with_title(url, None).await
}

pub async fn am_start_url_with_title(url: &str, title: Option<&str>) -> anyhow::Result<()> {
    debug!("am_start_url_with_title: url: {url}, title={title:?}");

    with_jni_activity(|env, activity_ref| {
        let url_j = env.new_string(url)?;
        let title_j = env.new_string(title.unwrap_or(""))?;

        call_java_method(
            env,
            activity_ref,
            "playVideo",
            "(Ljava/lang/String;Ljava/lang/String;)V",
            &[JValue::Object(&url_j), JValue::Object(&title_j)],
        )
    })
}

pub async fn set_pause(pause: bool) -> anyhow::Result<()> {
    debug!("set_pause: pause: {}", pause);
    let value: jboolean = if pause { 1 } else { 0 };

    with_jni_activity(|env, activity_ref| {
        call_java_method(
            env,
            activity_ref,
            "setPause",
            "(Z)V",
            &[JValue::Bool(value)],
        )
    })
}

pub async fn seek_relative(seconds: i32) -> anyhow::Result<()> {
    debug!("seek_relative: seconds: {}", seconds);

    with_jni_activity(|env, activity_ref| {
        call_java_method(
            env,
            activity_ref,
            "seekRelative",
            "(I)V",
            &[JValue::Int(seconds)],
        )
    })
}

pub async fn set_volume_percent(value: i32) -> anyhow::Result<()> {
    debug!("set_volume_percent: value: {}", value);

    with_jni_activity(|env, activity_ref| {
        call_java_method(
            env,
            activity_ref,
            "setVolumePercent",
            "(I)V",
            &[JValue::Int(value)],
        )
    })
}

pub async fn get_volume_percent() -> anyhow::Result<i32> {
    with_jni_activity(|env, activity_ref| {
        let result = env.call_method(activity_ref, "getVolumePercent", "()I", &[])?;
        Ok(result.i()?)
    })
}

pub async fn get_position() -> anyhow::Result<u64> {
    with_jni_activity(|env, activity_ref| {
        let result = env.call_method(activity_ref, "getPosition", "()I", &[])?;
        Ok(result.i()? as u64)
    })
}

pub async fn seek_to(position_ms: u64) -> anyhow::Result<()> {
    with_jni_activity(|env, activity_ref| {
        call_java_method(
            env,
            activity_ref,
            "seekTo",
            "(I)V",
            &[JValue::Int(position_ms as i32)],
        )
    })
}

pub async fn show_text(text: &str, duration_ms: i32) -> anyhow::Result<()> {
    debug!("show_text text={:?}, duration_ms={}", text, duration_ms);

    with_jni_activity(|env, activity_ref| {
        let text_j = env.new_string(text)?;
        let duration_j = jint::from(duration_ms);

        call_java_method(
            env,
            activity_ref,
            "showText",
            "(Ljava/lang/String;I)V",
            &[JValue::Object(&text_j), JValue::Int(duration_j)],
        )
    })
}

// // TODO: getting localized strings into Rust: `show_text()` sends raw UTF-8text over JNI; in order server to stay
// // locale-agnostic, we have to send a stable key and let Java map it
// // (key: "playback_failed", "volume_up", "downloading" ...)
// public void showLocalizedText(final String key, final int durationMs) {
//     runOnUiThread(() -> {
//         int resId = switch (key) {
//             case "playback_failed" -> R.string.msg_playback_failed;
//             case "volume_not_supported" -> R.string.msg_volume_not_supported;
//             default -> 0;
//         };
//         String text = resId != 0 ? getString(resId) : key;
//         Log.d(TAG, "showLocalizedText key=" + key + " text=" + text);
//         showText(text, durationMs);
//     });
// }
