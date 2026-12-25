pub fn tidy() {
    #[cfg(target_os = "android")]
    {
        const M_PURGE: i32 = -101;
        unsafe extern "C" {
            fn mallopt(option: i32, value: i32) -> i32;
        }
        unsafe { mallopt(M_PURGE, 0) };
    }
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        unsafe extern "C" {
            fn malloc_trim(rest: usize) -> i32;
        }
        unsafe { malloc_trim(0) };
    }
}
