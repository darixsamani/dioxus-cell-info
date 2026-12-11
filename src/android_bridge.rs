//! Minimal JNI bridge to the Kotlin `CellInfoPlugin`.
//!
//! `FindClass` resolves classes against the loader of the *calling thread*.
//! Dioxus runs its tasks on threads attached from native code, whose loader is
//! the system one and has never heard of the app's classes. The plugin class is
//! therefore loaded through the **Activity's** class loader instead, then
//! instantiated with the Activity as its only constructor argument.
//!
//! The `#[manganis::ffi]` block in `lib.rs` only tells `dx` to build and bundle
//! the `android/` Gradle module; no call goes through the macro's bindings.

use crate::error::{Error, Result};
use jni::objects::{GlobalRef, JClass, JObject, JString, JValue, JValueOwned};
use jni::{JNIEnv, JavaVM};

/// A constructed Kotlin plugin object plus the VM needed to call into it.
pub(crate) struct AndroidPlugin {
    instance: GlobalRef,
    vm: JavaVM,
}

fn bridge<E: std::fmt::Display>(context: &str) -> impl FnOnce(E) -> Error + '_ {
    move |e| Error::Bridge(format!("{context}: {e}"))
}

impl AndroidPlugin {
    /// Loads `class_name` through the Activity's loader and builds it.
    pub(crate) fn new(class_name: &str) -> Result<Self> {
        let android = ndk_context::android_context();
        // SAFETY: the pointer comes from `ndk-context`, which the Android glue
        // initialises with the process JavaVM before any Rust code runs.
        let vm = unsafe { JavaVM::from_raw(android.vm().cast()) }
            .map_err(bridge("cannot access the JavaVM"))?;
        let mut env = vm
            .attach_current_thread_permanently()
            .map_err(bridge("cannot attach the thread"))?;
        // SAFETY: `context()` is a global reference to the Activity owned by the host.
        let activity = unsafe { JObject::from_raw(android.context().cast()) };

        let loader = env
            .call_method(
                &activity,
                "getClassLoader",
                "()Ljava/lang/ClassLoader;",
                &[],
            )
            .and_then(|v| v.l())
            .map_err(bridge("getClassLoader"))?;
        let name = env.new_string(class_name).map_err(bridge("new_string"))?;
        let name_obj = JObject::from(name);
        let class_obj = env
            .call_method(
                loader,
                "loadClass",
                "(Ljava/lang/String;)Ljava/lang/Class;",
                &[JValue::Object(&name_obj)],
            )
            .and_then(|v| v.l())
            .map_err(|e| {
                clear_exception(&mut env);
                Error::Bridge(format!(
                    "{class_name} not found ({e}). Is the `android/` Gradle module of \
                     dioxus-cell-info built into the app? Build with `dx serve --platform android`."
                ))
            })?;
        let class = JClass::from(class_obj);
        let instance = env
            .new_object(
                class,
                "(Landroid/app/Activity;)V",
                &[JValue::Object(&activity)],
            )
            .map_err(|e| {
                clear_exception(&mut env);
                Error::Bridge(format!("cannot construct {class_name}: {e}"))
            })?;
        let instance = env
            .new_global_ref(instance)
            .map_err(bridge("new_global_ref"))?;
        // The Activity reference belongs to the host: never release it.
        std::mem::forget(activity);
        Ok(Self { instance, vm })
    }

    fn env(&self) -> Result<JNIEnv<'_>> {
        self.vm
            .attach_current_thread_permanently()
            .map_err(bridge("cannot attach the thread"))
    }

    fn call<'a>(
        &self,
        env: &mut JNIEnv<'a>,
        method: &str,
        sig: &str,
        args: &[JValue],
    ) -> Result<JValueOwned<'a>> {
        env.call_method(self.instance.as_obj(), method, sig, args)
            .map_err(|e| {
                clear_exception(env);
                Error::Bridge(format!("{method}: {e}"))
            })
    }

    /// `fun name()`
    pub(crate) fn call_unit(&self, method: &str) -> Result<()> {
        let mut env = self.env()?;
        self.call(&mut env, method, "()V", &[]).map(|_| ())
    }

    /// `fun name(a: String)`
    pub(crate) fn call_unit_str(&self, method: &str, a: &str) -> Result<()> {
        let mut env = self.env()?;
        let a = string(&mut env, a)?;
        self.call(
            &mut env,
            method,
            "(Ljava/lang/String;)V",
            &[JValue::Object(&a)],
        )
        .map(|_| ())
    }

    /// `fun name(a: String, b: String)`
    pub(crate) fn call_unit_str_str(&self, method: &str, a: &str, b: &str) -> Result<()> {
        let mut env = self.env()?;
        let a = string(&mut env, a)?;
        let b = string(&mut env, b)?;
        self.call(
            &mut env,
            method,
            "(Ljava/lang/String;Ljava/lang/String;)V",
            &[JValue::Object(&a), JValue::Object(&b)],
        )
        .map(|_| ())
    }

    /// `fun name(): String?`
    pub(crate) fn call_string(&self, method: &str) -> Result<Option<String>> {
        let mut env = self.env()?;
        let value = self.call(&mut env, method, "()Ljava/lang/String;", &[])?;
        read_string(&mut env, value, method)
    }

    /// `fun name(a: String, b: String): String?`
    pub(crate) fn call_string_str_str(
        &self,
        method: &str,
        a: &str,
        b: &str,
    ) -> Result<Option<String>> {
        let mut env = self.env()?;
        let a = string(&mut env, a)?;
        let b = string(&mut env, b)?;
        let value = self.call(
            &mut env,
            method,
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
            &[JValue::Object(&a), JValue::Object(&b)],
        )?;
        read_string(&mut env, value, method)
    }
}

fn clear_exception(env: &mut JNIEnv<'_>) {
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
    }
}

fn string<'a>(env: &mut JNIEnv<'a>, value: &str) -> Result<JObject<'a>> {
    env.new_string(value)
        .map(JObject::from)
        .map_err(bridge("cannot pass a string to Kotlin"))
}

fn read_string(
    env: &mut JNIEnv<'_>,
    value: JValueOwned<'_>,
    method: &str,
) -> Result<Option<String>> {
    let object = value
        .l()
        .map_err(|e| Error::Bridge(format!("{method} did not return an object: {e}")))?;
    if object.is_null() {
        return Ok(None);
    }
    let jstring = JString::from(object);
    let text = env
        .get_string(&jstring)
        .map(String::from)
        .map_err(|e| Error::Bridge(format!("{method}: invalid string: {e}")))?;
    Ok(Some(text))
}
