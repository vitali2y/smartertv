// JNI bridge and async wrappers calling Java Activity methods

use anyhow::anyhow;
use jni::{
    JNIEnv, JavaVM,
    objects::{GlobalRef, JObject, JString, JValue},
    sys::{jboolean, jint},
};
use log::{debug, error};
use std::sync::OnceLock;

use crate::CliArgs;

static JNI_CONTEXT: OnceLock<(JavaVM, GlobalRef)> = OnceLock::new();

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
    let _ = android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Debug)
            .with_tag("smartertv"),
    );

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

    let _ = JNI_CONTEXT.set((vm, activity_ref));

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
}

pub async fn am_start_url(url: &str) -> anyhow::Result<()> {
    am_start_url_with_title(url, None).await
}

pub async fn am_start_url_with_title(url: &str, title: Option<&str>) -> anyhow::Result<()> {
    debug!("am_start_url_with_title: url: {url}, title={title:?}");

    let (vm, activity_ref) = JNI_CONTEXT
        .get()
        .ok_or_else(|| anyhow!("am_start_url_with_title: JNI Context not initialized"))?;

    let mut env = vm.attach_current_thread()?;
    let url_j = env.new_string(url)?;
    let title_j = env.new_string(title.unwrap_or(""))?;

    env.call_method(
        activity_ref.as_obj(),
        "playVideo",
        "(Ljava/lang/String;Ljava/lang/String;)V",
        &[JValue::Object(&url_j), JValue::Object(&title_j)],
    )?;

    Ok(())
}

pub async fn set_pause(pause: bool) -> anyhow::Result<()> {
    debug!("set_pause: pause: {}", pause);

    let (vm, activity_ref) = JNI_CONTEXT
        .get()
        .ok_or_else(|| anyhow!("set_pause: JNI Context not initialized"))?;

    let mut env = vm.attach_current_thread()?;
    let value: jboolean = if pause { 1 } else { 0 };

    env.call_method(
        activity_ref.as_obj(),
        "setPause",
        "(Z)V",
        &[JValue::Bool(value)],
    )?;

    Ok(())
}

pub async fn seek_relative(seconds: i32) -> anyhow::Result<()> {
    debug!("seek_relative: seconds: {}", seconds);

    let (vm, activity_ref) = JNI_CONTEXT
        .get()
        .ok_or_else(|| anyhow!("seek_relative: JNI Context not initialized"))?;

    let mut env = vm.attach_current_thread()?;

    env.call_method(
        activity_ref.as_obj(),
        "seekRelative",
        "(I)V",
        &[JValue::Int(seconds)],
    )?;

    Ok(())
}

pub async fn set_volume_percent(value: i32) -> anyhow::Result<()> {
    debug!("set_volume_percent: value: {}", value);

    let (vm, activity_ref) = JNI_CONTEXT
        .get()
        .ok_or_else(|| anyhow!("JNI Context not initialized"))?;

    let mut env = vm.attach_current_thread()?;

    env.call_method(
        activity_ref.as_obj(),
        "setVolumePercent",
        "(I)V",
        &[JValue::Int(value)],
    )?;

    Ok(())
}

pub async fn get_volume_percent() -> anyhow::Result<i32> {
    let (vm, activity_ref) = JNI_CONTEXT
        .get()
        .ok_or_else(|| anyhow::anyhow!("get_volume_percent: JNI Context not initialized"))?;

    let mut env = vm.attach_current_thread()?;
    let result = env.call_method(activity_ref.as_obj(), "getVolumePercent", "()I", &[])?;

    Ok(result.i()?)
}

pub async fn get_position() -> anyhow::Result<u64> {
    let (vm, activity_ref) = JNI_CONTEXT
        .get()
        .ok_or_else(|| anyhow::anyhow!("get_position: JNI Context not initialized"))?;

    let mut env = vm.attach_current_thread()?;
    let result = env.call_method(activity_ref.as_obj(), "getPosition", "()I", &[])?;

    Ok(result.i()? as u64)
}

pub async fn seek_to(position_ms: u64) -> anyhow::Result<()> {
    let (vm, activity_ref) = JNI_CONTEXT
        .get()
        .ok_or_else(|| anyhow::anyhow!("seek_to: JNI Context not initialized"))?;

    let mut env = vm.attach_current_thread()?;
    env.call_method(
        activity_ref.as_obj(),
        "seekTo",
        "(I)V",
        &[JValue::Int(position_ms as i32)],
    )?;

    Ok(())
}

pub async fn show_text(text: &str, duration_ms: i32) -> anyhow::Result<()> {
    debug!("show_text text={:?}, duration_ms={}", text, duration_ms);

    let (vm, activity_ref) = JNI_CONTEXT
        .get()
        .ok_or_else(|| anyhow::anyhow!("show_text: JNI Context not initialized"))?;
    let mut env = vm.attach_current_thread()?;

    let text_j = env.new_string(text)?;
    let duration_j = jint::from(duration_ms);

    env.call_method(
        activity_ref.as_obj(),
        "showText",
        "(Ljava/lang/String;I)V",
        &[JValue::Object(&text_j), JValue::Int(duration_j)],
    )?;

    // env.call_method(
    //     activity_ref.as_obj(),
    //     "showText",
    //     "(Ljava/lang/String;I)V",
    //     &[JValue::Object(text_j.into()), JValue::Int(duration_j)],
    // )?;

    Ok(())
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
