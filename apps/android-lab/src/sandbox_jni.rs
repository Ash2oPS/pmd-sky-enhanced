//! JNI is confined here. No references or JVM-managed memory survive this call.
use super::{guarded, sandbox};
use jni_sys::{JNIEnv, jclass, jint, jlongArray, jstring};
use std::path::Path;

const MAX_UNITS: usize = 1024;

// SAFETY: The sole declaration is SaveProbeReceiver.probe(String, long[]).
// The VM supplies this thread's environment and live references of the declared
// types. Java creates the three-element output locally and reads it on return.
#[unsafe(no_mangle)]
unsafe extern "system" fn Java_org_skyfoundation_probe_SaveProbeReceiver_probe(
    env: *mut JNIEnv,
    _: jclass,
    root: jstring,
    output: jlongArray,
) -> jint {
    guarded(|| {
        if env.is_null() || root.is_null() || output.is_null() {
            return Err(-20);
        }
        // SAFETY: The JNI table is valid for this synchronous Java call.
        let table = unsafe { (*env).as_ref() }.ok_or(-20)?;
        let exception = table.ExceptionCheck.ok_or(-20)?;
        let check = || {
            // SAFETY: ExceptionCheck is allowed with an exception pending.
            if unsafe { exception(env) } != 0 {
                Err(-21)
            } else {
                Ok(())
            }
        };
        check()?;
        // SAFETY: Non-null Java String and long[] per the static signature.
        let n = unsafe { table.GetStringLength.ok_or(-20)?(env, root) };
        check()?;
        // SAFETY: The local array reference is valid on this thread.
        let count = unsafe { table.GetArrayLength.ok_or(-20)?(env, output) };
        check()?;
        if n <= 0 || n as usize > MAX_UNITS || count != 3 {
            return Err(-20);
        }
        let mut units = [0u16; MAX_UNITS];
        // SAFETY: The full UTF-16 region fits the initialized Rust array.
        unsafe { table.GetStringRegion.ok_or(-20)?(env, root, 0, n, units.as_mut_ptr()) };
        check()?;
        let root = String::from_utf16(&units[..n as usize]).map_err(|_| -22)?;
        let timings = sandbox::run(Path::new(&root))?;
        // SAFETY: Both arrays have three elements. jlong is i64. The VM copies
        // synchronously and the worker retains exclusive access until return.
        unsafe { table.SetLongArrayRegion.ok_or(-20)?(env, output, 0, 3, timings.as_ptr()) };
        check()?;
        Ok(1)
    })
}
