pub mod tabs;

#[cfg(target_os = "android")]
mod android {
    use jni::objects::{JObject, JString};
    use jni::sys::jstring;
    use jni::JNIEnv;
    #[unsafe(no_mangle)]
    pub extern "system" fn Java_dev_rustbrow_MainActivity_normalize(
        mut env: JNIEnv, _activity: JObject, input: JString
    ) -> jstring {
        let raw: String = match env.get_string(&input) {
            Ok(s) => s.into(),
            Err(_) => return std::ptr::null_mut(),
        };
        let url = crate::tabs::normalize_input(&raw).unwrap_or_default();
        env.new_string(url).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
    }
}
