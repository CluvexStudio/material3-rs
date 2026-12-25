use std::ffi::{CStr, c_char, c_int, c_void};
use std::sync::OnceLock;

pub type Pointer = *mut c_void;

unsafe extern "C" {
    fn dlopen(name: *const c_char, flags: c_int) -> Pointer;
    fn dlsym(library: Pointer, name: *const c_char) -> Pointer;
}

fn open(name: &CStr) -> Option<Pointer> {
    const RTLD_NOW: c_int = 2;
    let library = unsafe { dlopen(name.as_ptr(), RTLD_NOW) };
    (!library.is_null()).then_some(library)
}

macro_rules! functions {
    ($table:ident {
        $($field:ident = $name:literal ($($arg:ty),*) $(-> $result:ty)?;)*
    }) => {
        pub struct $table {
            $(pub $field: unsafe extern "C" fn($($arg),*) $(-> $result)?,)*
        }

        impl $table {
            fn find(find: impl Fn(&CStr) -> Pointer) -> Option<Self> {
                Some(Self {
                    $($field: {
                        let address = find($name);
                        if address.is_null() {
                            return None;
                        }
                        unsafe {
                            std::mem::transmute::<
                                Pointer,
                                unsafe extern "C" fn($($arg),*) $(-> $result)?,
                            >(address)
                        }
                    },)*
                })
            }
        }
    };
}

functions! {
    Egl {
        bind_api = c"eglBindAPI" (u32) -> u32;
        choose_config = c"eglChooseConfig"
            (Pointer, *const c_int, *mut Pointer, c_int, *mut c_int) -> u32;
        create_context = c"eglCreateContext" (Pointer, Pointer, Pointer, *const c_int) -> Pointer;
        create_pbuffer_surface = c"eglCreatePbufferSurface"
            (Pointer, Pointer, *const c_int) -> Pointer;
        create_window_surface = c"eglCreateWindowSurface"
            (Pointer, Pointer, Pointer, *const c_int) -> Pointer;
        destroy_context = c"eglDestroyContext" (Pointer, Pointer) -> u32;
        destroy_surface = c"eglDestroySurface" (Pointer, Pointer) -> u32;
        get_config_attrib = c"eglGetConfigAttrib" (Pointer, Pointer, c_int, *mut c_int) -> u32;
        get_current_context = c"eglGetCurrentContext" () -> Pointer;
        get_display = c"eglGetDisplay" (Pointer) -> Pointer;
        get_error = c"eglGetError" () -> c_int;
        get_proc_address = c"eglGetProcAddress" (*const c_char) -> Pointer;
        initialize = c"eglInitialize" (Pointer, *mut c_int, *mut c_int) -> u32;
        make_current = c"eglMakeCurrent" (Pointer, Pointer, Pointer, Pointer) -> u32;
        query_string = c"eglQueryString" (Pointer, c_int) -> *const c_char;
        query_surface = c"eglQuerySurface" (Pointer, Pointer, c_int, *mut c_int) -> u32;
        swap_buffers = c"eglSwapBuffers" (Pointer, Pointer) -> u32;
        swap_interval = c"eglSwapInterval" (Pointer, c_int) -> u32;
    }
}

functions! {
    Gl {
        active_texture = c"glActiveTexture" (u32);
        attach_shader = c"glAttachShader" (u32, u32);
        bind_buffer = c"glBindBuffer" (u32, u32);
        bind_framebuffer = c"glBindFramebuffer" (u32, u32);
        bind_texture = c"glBindTexture" (u32, u32);
        bind_vertex_array = c"glBindVertexArray" (u32);
        blend_func = c"glBlendFunc" (u32, u32);
        buffer_data = c"glBufferData" (u32, isize, *const c_void, u32);
        clear = c"glClear" (u32);
        clear_color = c"glClearColor" (f32, f32, f32, f32);
        compile_shader = c"glCompileShader" (u32);
        create_program = c"glCreateProgram" () -> u32;
        create_shader = c"glCreateShader" (u32) -> u32;
        delete_framebuffers = c"glDeleteFramebuffers" (c_int, *const u32);
        delete_shader = c"glDeleteShader" (u32);
        delete_textures = c"glDeleteTextures" (c_int, *const u32);
        disable = c"glDisable" (u32);
        draw_arrays_instanced = c"glDrawArraysInstanced" (u32, c_int, c_int, c_int);
        enable = c"glEnable" (u32);
        enable_vertex_attrib_array = c"glEnableVertexAttribArray" (u32);
        framebuffer_texture = c"glFramebufferTexture2D" (u32, u32, u32, u32, c_int);
        gen_buffers = c"glGenBuffers" (c_int, *mut u32);
        gen_framebuffers = c"glGenFramebuffers" (c_int, *mut u32);
        gen_textures = c"glGenTextures" (c_int, *mut u32);
        gen_vertex_arrays = c"glGenVertexArrays" (c_int, *mut u32);
        get_error = c"glGetError" () -> u32;
        get_integer = c"glGetIntegerv" (u32, *mut c_int);
        get_program = c"glGetProgramiv" (u32, u32, *mut c_int);
        get_program_info_log = c"glGetProgramInfoLog" (u32, c_int, *mut c_int, *mut c_char);
        get_uniform_location = c"glGetUniformLocation" (u32, *const c_char) -> c_int;
        link_program = c"glLinkProgram" (u32);
        pixel_store = c"glPixelStorei" (u32, c_int);
        release_shader_compiler = c"glReleaseShaderCompiler" ();
        scissor = c"glScissor" (c_int, c_int, c_int, c_int);
        shader_source = c"glShaderSource" (u32, c_int, *const *const c_char, *const c_int);
        tex_parameter = c"glTexParameteri" (u32, u32, c_int);
        tex_storage = c"glTexStorage2D" (u32, c_int, u32, c_int, c_int);
        tex_sub_image = c"glTexSubImage2D"
            (u32, c_int, c_int, c_int, c_int, c_int, u32, u32, *const c_void);
        uniform_1i = c"glUniform1i" (c_int, c_int);
        uniform_4f = c"glUniform4f" (c_int, f32, f32, f32, f32);
        use_program = c"glUseProgram" (u32);
        vertex_attrib_divisor = c"glVertexAttribDivisor" (u32, u32);
        vertex_attrib_i_pointer = c"glVertexAttribIPointer"
            (u32, c_int, u32, c_int, *const c_void);
        vertex_attrib_pointer = c"glVertexAttribPointer"
            (u32, c_int, u32, u8, c_int, *const c_void);
        viewport = c"glViewport" (c_int, c_int, c_int, c_int);
    }
}

functions! {
    WaylandEgl {
        create = c"wl_egl_window_create" (Pointer, c_int, c_int) -> Pointer;
        destroy = c"wl_egl_window_destroy" (Pointer);
        resize = c"wl_egl_window_resize" (Pointer, c_int, c_int, c_int, c_int);
    }
}

impl Egl {
    pub fn get() -> Option<&'static Self> {
        static EGL: OnceLock<Option<Egl>> = OnceLock::new();
        let load = || {
            let name = if cfg!(target_os = "android") { c"libEGL.so" } else { c"libEGL.so.1" };
            let library = open(name)?;
            Self::find(|name| unsafe { dlsym(library, name.as_ptr()) })
        };
        EGL.get_or_init(load).as_ref()
    }

    pub fn extension(&self, name: &CStr) -> Option<Pointer> {
        let address = unsafe { (self.get_proc_address)(name.as_ptr()) };
        (!address.is_null()).then_some(address)
    }
}

impl Gl {
    pub fn get(egl: &Egl) -> Option<&'static Self> {
        static GL: OnceLock<Option<Gl>> = OnceLock::new();
        let find = |name: &CStr| unsafe { (egl.get_proc_address)(name.as_ptr()) };
        GL.get_or_init(|| Self::find(find)).as_ref()
    }
}

impl WaylandEgl {
    pub fn get() -> Option<&'static Self> {
        static WAYLAND: OnceLock<Option<WaylandEgl>> = OnceLock::new();
        let load = || {
            let library = open(c"libwayland-egl.so.1")?;
            Self::find(|name| unsafe { dlsym(library, name.as_ptr()) })
        };
        WAYLAND.get_or_init(load).as_ref()
    }
}
