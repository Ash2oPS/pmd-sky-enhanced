//! Diagnostic Activity and a separate, synthetic private-storage probe.
//! Each rendering Looper owns exactly one Surface. No guest or personal data.
#![cfg(target_os = "android")]

mod sandbox;
mod sandbox_jni;

use gpu_probe::{Gpu, TILES, draw, wgpu};
use jni_sys::{JNIEnv, jclass, jint, jlong, jobject};
use ndk::native_window::NativeWindow;
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};
use sky_core::clock::{Clock, Speed};
use std::cell::RefCell;
use std::panic::catch_unwind;
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

struct AndroidWindow(NativeWindow);

impl HasWindowHandle for AndroidWindow {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.0.window_handle()
    }
}
impl HasDisplayHandle for AndroidWindow {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(DisplayHandle::android())
    }
}

struct Shared {
    gpu: Gpu,
    // Surface configuration may wait for idle. Never race it against submits.
    queue: Mutex<()>,
}
static DEVICE: Mutex<Weak<Shared>> = Mutex::new(Weak::new());

fn device() -> Result<Arc<Shared>, i32> {
    let mut slot = DEVICE.lock().map_err(|_| -11)?;
    if let Some(shared) = slot.upgrade() {
        return Ok(shared);
    }
    let shared = Arc::new(Shared {
        gpu: Gpu::open(false).map_err(|_| -12)?,
        queue: Mutex::new(()),
    });
    *slot = Arc::downgrade(&shared);
    Ok(shared)
}

struct Screen {
    surface: wgpu::Surface<'static>,
    pipeline: wgpu::RenderPipeline,
    config: wgpu::SurfaceConfiguration,
    shared: Arc<Shared>,
}

impl Screen {
    fn new(window: NativeWindow, width: u32, height: u32) -> Result<Self, i32> {
        let shared = device()?;
        let gpu = &shared.gpu;
        let surface = gpu
            .instance
            .create_surface(AndroidWindow(window))
            .map_err(|_| -13)?;
        let mut config = surface
            .get_default_config(&gpu.adapter, width, height)
            .ok_or(-14)?;
        config.present_mode = wgpu::PresentMode::Fifo;
        let pipeline = gpu.pipeline(config.format);
        {
            let _guard = shared.queue.lock().map_err(|_| -15)?;
            surface.configure(&gpu.device, &config);
        }
        Ok(Self {
            surface,
            pipeline,
            config,
            shared,
        })
    }

    fn frame(&mut self) -> Result<i32, i32> {
        use wgpu::CurrentSurfaceTexture as Current;
        let gpu = &self.shared.gpu;
        let (frame, reset) = match self.surface.get_current_texture() {
            Current::Success(f) => (f, false),
            Current::Suboptimal(f) => (f, true),
            Current::Timeout | Current::Occluded => return Ok(0),
            Current::Outdated => {
                let _guard = self.shared.queue.lock().map_err(|_| -15)?;
                self.surface.configure(&gpu.device, &self.config);
                return Ok(0);
            }
            Current::Lost => return Err(-16),
            Current::Validation => return Err(-17),
        };
        let view = frame.texture.create_view(&Default::default());
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        draw(&mut enc, &view, &self.pipeline, None, TILES);
        let _guard = self.shared.queue.lock().map_err(|_| -15)?;
        gpu.queue.submit([enc.finish()]);
        gpu.queue.present(frame);
        drop(view);
        if reset {
            self.surface.configure(&gpu.device, &self.config);
        }
        Ok(1)
    }
}

thread_local! {
    static OUTPUT: RefCell<Option<Screen>> = const { RefCell::new(None) };
    static CLOCK: RefCell<Clock> = RefCell::default();
}

fn guarded(callback: impl FnOnce() -> Result<i32, i32> + std::panic::UnwindSafe) -> jint {
    match catch_unwind(callback) {
        Ok(Ok(value)) | Ok(Err(value)) => value,
        Err(_) => -99,
    }
}

// SAFETY: Each exported symbol below has a single matching static native Java
// declaration in LabActivity. No unwinding crosses the JNI boundary. No Java
// local reference or JNIEnv is stored. The Java owner synchronously detaches
// its worker before returning from surfaceDestroyed.
#[unsafe(no_mangle)]
unsafe extern "system" fn Java_org_skyfoundation_probe_LabActivity_attach(
    env: *mut JNIEnv,
    _: jclass,
    surface: jobject,
    width: jint,
    height: jint,
) -> jint {
    guarded(|| {
        if env.is_null() || surface.is_null() || width <= 0 || height <= 0 {
            return Err(-10);
        }
        OUTPUT.with_borrow_mut(|out| {
            drop(out.take());
            // SAFETY: The Java argument is a live android.view.Surface on this
            // calling thread. NativeWindow acquires a reference and releases it
            // on Drop. The surface owns the handle for the entire swapchain.
            let window = unsafe { NativeWindow::from_surface(env, surface) }.ok_or(-10)?;
            *out = Some(Screen::new(window, width as u32, height as u32)?);
            Ok(1)
        })
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_org_skyfoundation_probe_LabActivity_frame(
    _: *mut JNIEnv,
    _: jclass,
) -> jint {
    guarded(|| OUTPUT.with_borrow_mut(|out| out.as_mut().ok_or(-18)?.frame()))
}

#[unsafe(no_mangle)]
extern "system" fn Java_org_skyfoundation_probe_LabActivity_detach(
    _: *mut JNIEnv,
    _: jclass,
) -> jint {
    guarded(|| {
        OUTPUT.with_borrow_mut(|out| {
            if let Some(screen) = out.take() {
                screen.shared.gpu.wait().map_err(|_| -19)?;
            }
            Ok(1)
        })
    })
}

// Runs on the Activity thread only. No presentation worker advances this clock.
#[unsafe(no_mangle)]
extern "system" fn Java_org_skyfoundation_probe_LabActivity_advance(
    _: *mut JNIEnv,
    _: jclass,
    ns: jlong,
) -> jint {
    guarded(|| {
        CLOCK.with_borrow_mut(|clock| {
            if ns < 0 {
                *clock = Clock::default();
                return Ok(0);
            }
            Ok(clock.due(Duration::from_nanos(ns as u64), Speed::Normal, 12) as i32)
        })
    })
}
