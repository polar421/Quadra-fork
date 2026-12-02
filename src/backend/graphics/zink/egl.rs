use std::ffi::{CStr, c_char, c_void};

pub(in crate::backend::graphics) fn context() -> Result<(String, String), String> {
    type EglGetDisplay = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
    type EglGetProcAddress = unsafe extern "C" fn(*const c_char) -> *const c_void;
    type EglGetError = unsafe extern "C" fn() -> u32;
    type EglInitialize = unsafe extern "C" fn(*mut c_void, *mut i32, *mut i32) -> u32;
    type EglBindApi = unsafe extern "C" fn(u32) -> u32;
    type EglChooseConfig =
        unsafe extern "C" fn(*mut c_void, *const i32, *mut *mut c_void, i32, *mut i32) -> u32;
    type EglCreatePbufferSurface =
        unsafe extern "C" fn(*mut c_void, *mut c_void, *const i32) -> *mut c_void;
    type EglCreateContext =
        unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, *const i32) -> *mut c_void;
    type EglMakeCurrent =
        unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void) -> u32;
    type GlGetString = unsafe extern "C" fn(u32) -> *const c_char;

    const EGL_OPENGL_API: u32 = 0x30A2;
    const EGL_SURFACE_TYPE: i32 = 0x3033;
    const EGL_PBUFFER_BIT: i32 = 0x0001;
    const EGL_RENDERABLE_TYPE: i32 = 0x3040;
    const EGL_OPENGL_BIT: i32 = 0x0008;
    const EGL_RED_SIZE: i32 = 0x3024;
    const EGL_GREEN_SIZE: i32 = 0x3023;
    const EGL_BLUE_SIZE: i32 = 0x3022;
    const EGL_ALPHA_SIZE: i32 = 0x3021;
    const EGL_NONE: i32 = 0x3038;
    const EGL_WIDTH: i32 = 0x3057;
    const EGL_HEIGHT: i32 = 0x3056;
    const EGL_CONTEXT_MAJOR_VERSION: i32 = 0x3098;
    const EGL_CONTEXT_MINOR_VERSION: i32 = 0x30FB;
    const EGL_CONTEXT_OPENGL_PROFILE_MASK: i32 = 0x30FD;
    const EGL_CONTEXT_OPENGL_CORE_PROFILE_BIT: i32 = 0x0001;
    const GL_RENDERER: u32 = 0x1F01;
    const GL_VERSION: u32 = 0x1F02;

    macro_rules! egl_symbol {
        ($library:expr, $name:literal, $type:ty) => {
            *$library
                .get::<$type>(concat!($name, "\0").as_bytes())
                .map_err(|error| format!("The EGL symbol {} is missing: {error}", $name))?
        };
    }

    unsafe {
        let library = Box::leak(Box::new(libloading::Library::new("libEGL.so.1").map_err(
            |error| format!("The EGL library couldn't be loaded (libEGL.so.1): {error}"),
        )?));
        let get_display: EglGetDisplay = egl_symbol!(library, "eglGetDisplay", EglGetDisplay);
        let get_proc: EglGetProcAddress =
            egl_symbol!(library, "eglGetProcAddress", EglGetProcAddress);
        let get_error: EglGetError = egl_symbol!(library, "eglGetError", EglGetError);
        let initialize: EglInitialize = egl_symbol!(library, "eglInitialize", EglInitialize);
        let bind_api: EglBindApi = egl_symbol!(library, "eglBindAPI", EglBindApi);
        let choose_config: EglChooseConfig =
            egl_symbol!(library, "eglChooseConfig", EglChooseConfig);
        let create_surface: EglCreatePbufferSurface =
            egl_symbol!(library, "eglCreatePbufferSurface", EglCreatePbufferSurface);
        let create_context: EglCreateContext =
            egl_symbol!(library, "eglCreateContext", EglCreateContext);
        let make_current: EglMakeCurrent = egl_symbol!(library, "eglMakeCurrent", EglMakeCurrent);

        let display = get_display(std::ptr::null_mut());
        if display.is_null() {
            return Err(format!(
                "EGL couldn't open a display (error 0x{:x}).",
                get_error()
            ));
        }
        let mut major = 0;
        let mut minor = 0;
        if initialize(display, &mut major, &mut minor) == 0 {
            return Err(format!(
                "EGL couldn't initialize (error 0x{:x}).",
                get_error()
            ));
        }
        if bind_api(EGL_OPENGL_API) == 0 {
            return Err(format!(
                "EGL doesn't support OpenGL (error 0x{:x}).",
                get_error()
            ));
        }

        let config_attributes = [
            EGL_SURFACE_TYPE,
            EGL_PBUFFER_BIT,
            EGL_RENDERABLE_TYPE,
            EGL_OPENGL_BIT,
            EGL_RED_SIZE,
            8,
            EGL_GREEN_SIZE,
            8,
            EGL_BLUE_SIZE,
            8,
            EGL_ALPHA_SIZE,
            8,
            EGL_NONE,
        ];
        let mut config = std::ptr::null_mut();
        let mut config_count = 0;
        if choose_config(
            display,
            config_attributes.as_ptr(),
            &mut config,
            1,
            &mut config_count,
        ) == 0
            || config_count == 0
        {
            return Err(format!(
                "EGL found no OpenGL configuration (error 0x{:x}).",
                get_error()
            ));
        }

        let surface_attributes = [EGL_WIDTH, 1, EGL_HEIGHT, 1, EGL_NONE];
        let surface = create_surface(display, config, surface_attributes.as_ptr());
        if surface.is_null() {
            return Err(format!(
                "EGL couldn't create a probe surface (error 0x{:x}).",
                get_error()
            ));
        }
        let context_attributes = [
            EGL_CONTEXT_MAJOR_VERSION,
            3,
            EGL_CONTEXT_MINOR_VERSION,
            3,
            EGL_CONTEXT_OPENGL_PROFILE_MASK,
            EGL_CONTEXT_OPENGL_CORE_PROFILE_BIT,
            EGL_NONE,
        ];
        let context = create_context(
            display,
            config,
            std::ptr::null_mut(),
            context_attributes.as_ptr(),
        );
        if context.is_null() {
            return Err(format!(
                "The OpenGL probe couldn't create a 3.3 context (error 0x{:x}).",
                get_error()
            ));
        }
        if make_current(display, surface, surface, context) == 0 {
            return Err(format!(
                "The OpenGL probe couldn't make its context current (error 0x{:x}).",
                get_error()
            ));
        }

        let get_string_pointer = get_proc(c"glGetString".as_ptr());
        if get_string_pointer.is_null() {
            return Err("EGL didn't provide glGetString.".to_owned());
        }
        let get_string: GlGetString = std::mem::transmute(get_string_pointer);
        let renderer = c_string(get_string(GL_RENDERER))
            .ok_or_else(|| "The OpenGL probe didn't report its renderer.".to_owned())?;
        let version = c_string(get_string(GL_VERSION))
            .ok_or_else(|| "The OpenGL probe didn't report its version.".to_owned())?;
        Ok((renderer, version))
    }
}

fn c_string(pointer: *const c_char) -> Option<String> {
    if pointer.is_null() {
        None
    } else {
        Some(
            unsafe { CStr::from_ptr(pointer) }
                .to_string_lossy()
                .into_owned(),
        )
    }
}
