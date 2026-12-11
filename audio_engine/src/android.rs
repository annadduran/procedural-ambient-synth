//! Android-only JNI glue (compiled only for `target_os = "android"`).
//!
//! Two jobs:
//! 1. `nativeInit`: hands the `JavaVM` and the application `Context` to
//!    `ndk-context`. `cpal`'s AAudio backend needs them to query the audio
//!    system; without this it would panic when opening the device.
//! 2. Thin JNI wrappers (`nativeCreate`, `nativeSetPlaying`, ...) that forward
//!    to the safe C API in [`crate::ffi`]. They take no pointers other than the
//!    JNI environment, which they never dereference.
//!
//! Kotlin counterpart: `com.ambientsynth.engine.NativeEngine`.

#![allow(non_snake_case)] // JNI symbol names are dictated by the JVM.
#![allow(unsafe_code)] // one audited `unsafe` block (see SAFETY comment) + exports.

use crate::ffi;
use jni::{EnvUnowned, errors::ThrowRuntimeExAndDefault, objects::JObject};
use std::ffi::c_void;
use std::sync::Once;

static INIT: Once = Once::new();

/// Stores the JavaVM and a global reference to the app Context (once per process).
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_ambientsynth_engine_NativeEngine_nativeInit<'local>(
    mut env: EnvUnowned<'local>,
    _this: JObject<'local>,
    context: JObject<'local>,
) {
    env.with_env(|env| -> jni::errors::Result<()> {
        INIT.call_once(|| {
            if let (Ok(vm), Ok(global)) = (env.get_java_vm(), env.new_global_ref(&context)) {
                // SAFETY: `vm` is the process-wide JavaVM and `global` is a JNI
                // global reference, so both stay valid for the whole process.
                // We leak `global` on purpose so the Context is never released,
                // and `Once` guarantees this runs a single time.
                unsafe {
                    ndk_context::initialize_android_context(
                        vm.get_raw().cast::<c_void>(),
                        global.as_raw().cast::<c_void>(),
                    );
                }
                std::mem::forget(global);
            }
        });
        Ok(())
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_ambientsynth_engine_NativeEngine_nativeCreate(
    _env: *mut c_void,
    _this: *mut c_void,
) -> i64 {
    ffi::engine_create() as i64
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_ambientsynth_engine_NativeEngine_nativeDestroy(
    _env: *mut c_void,
    _this: *mut c_void,
    handle: i64,
) -> i32 {
    ffi::engine_destroy(handle as u64)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_ambientsynth_engine_NativeEngine_nativeSetPlaying(
    _env: *mut c_void,
    _this: *mut c_void,
    handle: i64,
    playing: i32,
) -> i32 {
    ffi::engine_set_playing(handle as u64, playing)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_ambientsynth_engine_NativeEngine_nativeSetLayerVolume(
    _env: *mut c_void,
    _this: *mut c_void,
    handle: i64,
    layer: i32,
    volume: f32,
) -> i32 {
    ffi::engine_set_layer_volume(handle as u64, layer, volume)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_ambientsynth_engine_NativeEngine_nativeSetMasterVolume(
    _env: *mut c_void,
    _this: *mut c_void,
    handle: i64,
    volume: f32,
) -> i32 {
    ffi::engine_set_master_volume(handle as u64, volume)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_ambientsynth_engine_NativeEngine_nativeGetUnderruns(
    _env: *mut c_void,
    _this: *mut c_void,
    handle: i64,
) -> i64 {
    ffi::engine_get_underruns(handle as u64)
}
