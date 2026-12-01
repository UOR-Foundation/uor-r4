//! Synchronous Linux x86_64 CUDA driver adapter for the three sealed SM89 cubins.
#![cfg(target_os = "linux")]
#![cfg(target_arch = "x86_64")]
use sha2::{Digest, Sha256};
use std::{
    ffi::{c_char, c_int, c_uint, c_void, CString},
    marker::PhantomData,
    mem::{size_of, MaybeUninit},
    ptr,
    sync::Arc,
};

type Result<T> = std::result::Result<T, DriverError>;
type Handle = *mut c_void;
type DevicePtr = u64;
type Status = c_int;

const P4_SHA: &str = "7b12da42688cdd704ca042d1a0d928683ca21178eca124e011b2f58afeffaa74";
const LEXICAL_SHA: &str = env!("LEXICAL_CUBIN_SHA");
const SOURCE_SHA: &str = env!("SOURCE_ENTRY_CUBIN_SHA");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Image {
    P4,
    Lexical,
    Source,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kernel {
    Prior,
    Capture,
    Fit,
    Evaluate,
    SourceEvaluate,
}

fn kernel(image: Image, name: &str) -> Result<Kernel> {
    match (image, name) {
        (Image::P4, "p4_parity_batch_kernel") => Ok(Kernel::Prior),
        (Image::Lexical, "lexical_capture") => Ok(Kernel::Capture),
        (Image::Lexical, "lexical_fit") => Ok(Kernel::Fit),
        (Image::Lexical, "lexical_evaluate") => Ok(Kernel::Evaluate),
        (Image::Source, "source_entry_evaluate") => Ok(Kernel::SourceEvaluate),
        _ => Err(DriverError("unknown kernel for sealed cubin", -1)),
    }
}

fn check_launch(kernel: Kernel, cfg: &LaunchConfig, argc: usize) -> Result<()> {
    let (args, threads, max_blocks) = match kernel {
        Kernel::Prior => (41, 256, 64),
        Kernel::Capture => (5, 128, 6),
        Kernel::Fit => (12, 128, 1),
        Kernel::Evaluate => (10, 128, 670),
        Kernel::SourceEvaluate => (5, 128, 4096),
    };
    let (x, y, z) = cfg.grid_dim;
    if argc == args
        && (1..=max_blocks).contains(&x)
        && (y, z) == (1, 1)
        && cfg.block_dim == (threads, 1, 1)
        && cfg.shared_mem_bytes == 0
    {
        Ok(())
    } else {
        Err(DriverError("kernel launch is outside the sealed ABI", -1))
    }
}

#[link(name = "cuda")]
extern "C" {
    fn cuInit(flags: c_uint) -> Status;
    fn cuDeviceGet(device: *mut c_int, ordinal: c_int) -> Status;
    fn cuDeviceGetAttribute(value: *mut c_int, attr: c_int, device: c_int) -> Status;
    fn cuDeviceGetName(name: *mut c_char, len: c_int, device: c_int) -> Status;
    fn cuDeviceGetUuid_v2(uuid: *mut [u8; 16], device: c_int) -> Status;
    fn cuDevicePrimaryCtxRetain(context: *mut Handle, device: c_int) -> Status;
    fn cuDevicePrimaryCtxRelease_v2(device: c_int) -> Status;
    fn cuCtxSetCurrent(context: Handle) -> Status;
    fn cuCtxSynchronize() -> Status;
    fn cuModuleLoadData(module: *mut Handle, image: *const c_void) -> Status;
    fn cuModuleGetFunction(fun: *mut Handle, module: Handle, name: *const c_char) -> Status;
    fn cuModuleUnload(module: Handle) -> Status;
    fn cuMemAlloc_v2(dst: *mut DevicePtr, bytes: usize) -> Status;
    fn cuMemFree_v2(ptr: DevicePtr) -> Status;
    fn cuMemsetD8_v2(dst: DevicePtr, byte: u8, len: usize) -> Status;
    fn cuMemcpyHtoD_v2(dst: DevicePtr, src: *const c_void, bytes: usize) -> Status;
    fn cuMemcpyDtoH_v2(dst: *mut c_void, src: DevicePtr, bytes: usize) -> Status;
    fn cuLaunchKernel(
        fun: Handle,
        gx: c_uint,
        gy: c_uint,
        gz: c_uint,
        bx: c_uint,
        by: c_uint,
        bz: c_uint,
        dyn_shared: c_uint,
        stream: Handle,
        args: *mut *mut c_void,
        extra: *mut *mut c_void,
    ) -> Status;
}

#[derive(Debug)]
pub struct DriverError(&'static str, Status);
impl std::fmt::Display for DriverError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} failed ({})", self.0, self.1)
    }
}
impl std::error::Error for DriverError {}
fn check(operation: &'static str, status: Status) -> Result<()> {
    if status == 0 {
        Ok(())
    } else {
        Err(DriverError(operation, status))
    }
}

pub struct CudaContext {
    device: c_int,
    raw: Handle,
}
impl CudaContext {
    pub fn new(ordinal: c_int) -> Result<Arc<Self>> {
        // SAFETY: No flags are set and both outputs are live writable scalars.
        unsafe {
            check("cuInit", cuInit(0))?;
            let mut device = 0;
            check("cuDeviceGet", cuDeviceGet(&mut device, ordinal))?;
            let mut raw = ptr::null_mut();
            check(
                "cuDevicePrimaryCtxRetain",
                cuDevicePrimaryCtxRetain(&mut raw, device),
            )?;
            if raw.is_null() {
                cuDevicePrimaryCtxRelease_v2(device);
                return Err(DriverError("null retained CUDA context", -1));
            }
            let context = Arc::new(Self { device, raw });
            context.bind()?;
            Ok(context)
        }
    }
    fn bind(&self) -> Result<()> {
        // SAFETY: The primary context remains retained for self's lifetime.
        check("cuCtxSetCurrent", unsafe { cuCtxSetCurrent(self.raw) })
    }
    pub fn identity(&self) -> Result<(String, [u8; 16], (i32, i32))> {
        let mut name = [0u8; 128];
        let mut uuid = [0u8; 16];
        let mut major = 0;
        let mut minor = 0;
        // SAFETY: All buffers have the exact extent requested by the CUDA ABI.
        unsafe {
            check(
                "cuDeviceGetName",
                cuDeviceGetName(name.as_mut_ptr().cast(), 128, self.device),
            )?;
            check(
                "cuDeviceGetUuid_v2",
                cuDeviceGetUuid_v2(&mut uuid, self.device),
            )?;
            check(
                "cuDeviceGetAttribute major",
                cuDeviceGetAttribute(&mut major, 75, self.device),
            )?;
            check(
                "cuDeviceGetAttribute minor",
                cuDeviceGetAttribute(&mut minor, 76, self.device),
            )?;
        }
        let name = std::ffi::CStr::from_bytes_until_nul(&name)
            .map_err(|_| DriverError("CUDA name lacks terminator", -1))?;
        Ok((name.to_string_lossy().into_owned(), uuid, (major, minor)))
    }
    pub fn default_stream(self: &Arc<Self>) -> Arc<CudaStream> {
        Arc::new(CudaStream {
            context: self.clone(),
        })
    }
    pub fn load_cubin(self: &Arc<Self>, image: &'static [u8]) -> Result<Arc<CudaModule>> {
        let image_kind = check_cubin(image)?;
        self.bind()?;
        let mut raw = ptr::null_mut();
        // SAFETY: The caller provides a pinned static CUDA ELF image. The driver parses it.
        check("cuModuleLoadData", unsafe {
            cuModuleLoadData(&mut raw, image.as_ptr().cast())
        })?;
        if raw.is_null() {
            return Err(DriverError("null loaded CUDA module", -1));
        }
        Ok(Arc::new(CudaModule {
            context: self.clone(),
            raw,
            image: image_kind,
        }))
    }
}
impl Drop for CudaContext {
    fn drop(&mut self) {
        // SAFETY: Corresponds to this object's one successful primary-context retain.
        unsafe {
            cuDevicePrimaryCtxRelease_v2(self.device);
        }
    }
}
fn check_cubin(elf: &[u8]) -> Result<Image> {
    // CUDA ELF v64, little endian, executable, EM_CUDA, SM architecture 89.
    let valid = elf.len() >= 64
        && elf[..7] == *b"\x7fELF\x02\x01\x01"
        && elf[16..20] == [2, 0, 190, 0]
        && elf[49] == 89;
    if !valid {
        return Err(DriverError("expected precompiled SM89 CUDA ELF", -1));
    }
    match hex::encode(Sha256::digest(elf)).as_str() {
        P4_SHA => Ok(Image::P4),
        LEXICAL_SHA => Ok(Image::Lexical),
        SOURCE_SHA => Ok(Image::Source),
        _ => Err(DriverError("SM89 CUDA image SHA-256 differs", -1)),
    }
}
pub struct CudaModule {
    context: Arc<CudaContext>,
    raw: Handle,
    image: Image,
}
impl CudaModule {
    pub fn load_function(self: &Arc<Self>, name: &str) -> Result<CudaFunction> {
        let kind = kernel(self.image, name)?;
        let name = CString::new(name).map_err(|_| DriverError("kernel name contains NUL", -1))?;
        self.context.bind()?;
        let mut raw = ptr::null_mut();
        // SAFETY: The module remains loaded, and the kernel name is NUL-terminated.
        check("cuModuleGetFunction", unsafe {
            cuModuleGetFunction(&mut raw, self.raw, name.as_ptr())
        })?;
        if raw.is_null() {
            return Err(DriverError("null CUDA kernel handle", -1));
        }
        Ok(CudaFunction {
            module: self.clone(),
            raw,
            kind,
        })
    }
}
impl Drop for CudaModule {
    fn drop(&mut self) {
        if self.context.bind().is_ok() {
            // SAFETY: This is the matching unload of a successfully loaded image.
            unsafe {
                cuModuleUnload(self.raw);
            }
        }
    }
}
pub struct CudaFunction {
    module: Arc<CudaModule>,
    raw: Handle,
    kind: Kernel,
}
pub struct CudaStream {
    context: Arc<CudaContext>,
}
/// Plain fixed-width device representation. Every bit pattern is valid.
pub unsafe trait DeviceRepr: Copy {}
/// All zero bits denote a defined value.
pub unsafe trait ValidAsZeroBits: DeviceRepr {}
macro_rules! scalar {
    ($($ty:ty),*) => {
        $(unsafe impl DeviceRepr for $ty {}
          unsafe impl ValidAsZeroBits for $ty {})*
    }
}
scalar!(u8, i8, u16, i16, u32, i32, u64, i64, usize);

pub struct CudaSlice<T> {
    context: Arc<CudaContext>,
    raw: DevicePtr,
    len: usize,
    bytes: usize,
    element: PhantomData<T>,
}
impl<T> Drop for CudaSlice<T> {
    fn drop(&mut self) {
        if self.raw != 0 && self.context.bind().is_ok() {
            // SAFETY: This object exclusively owns the live allocation.
            unsafe {
                cuMemFree_v2(self.raw);
            }
        }
    }
}
impl CudaStream {
    fn alloc<T: DeviceRepr>(&self, len: usize) -> Result<CudaSlice<T>> {
        self.context.bind()?;
        let bytes = len
            .checked_mul(size_of::<T>())
            .ok_or(DriverError("device allocation overflow", -1))?;
        let mut raw = 0;
        if bytes != 0 {
            // SAFETY: The result pointer is writable and remains owned by the returned object.
            check("cuMemAlloc_v2", unsafe { cuMemAlloc_v2(&mut raw, bytes) })?;
            if raw == 0 {
                return Err(DriverError("null CUDA allocation", -1));
            }
        }
        Ok(CudaSlice {
            context: self.context.clone(),
            raw,
            len,
            bytes,
            element: PhantomData,
        })
    }
    pub fn alloc_zeros<T: ValidAsZeroBits>(&self, len: usize) -> Result<CudaSlice<T>> {
        let dst = self.alloc(len)?;
        if dst.bytes != 0 {
            // SAFETY: Writes exactly the allocated extent in its own current context.
            check("cuMemsetD8_v2", unsafe {
                cuMemsetD8_v2(dst.raw, 0, dst.bytes)
            })?;
        }
        Ok(dst)
    }
    pub fn clone_htod<T: DeviceRepr>(&self, src: &[T]) -> Result<CudaSlice<T>> {
        let dst = self.alloc(src.len())?;
        if dst.bytes != 0 {
            // SAFETY: Both spans have the same known byte length. The copy is synchronous.
            check("cuMemcpyHtoD_v2", unsafe {
                cuMemcpyHtoD_v2(dst.raw, src.as_ptr().cast(), dst.bytes)
            })?;
        }
        Ok(dst)
    }
    pub fn clone_dtoh<T: DeviceRepr>(&self, src: &CudaSlice<T>) -> Result<Vec<T>> {
        if self.context.raw != src.context.raw {
            return Err(DriverError("device copy context differs", -1));
        }
        self.context.bind()?;
        let mut dst = Vec::<MaybeUninit<T>>::with_capacity(src.len);
        if src.bytes != 0 {
            // SAFETY: The allocation is large enough and the driver initializes its full extent.
            check("cuMemcpyDtoH_v2", unsafe {
                cuMemcpyDtoH_v2(dst.as_mut_ptr().cast(), src.raw, src.bytes)
            })?;
        }
        let mut dst = std::mem::ManuallyDrop::new(dst);
        // SAFETY: DeviceRepr allows every copied bit pattern. MaybeUninit<T> has T's layout.
        Ok(unsafe { Vec::from_raw_parts(dst.as_mut_ptr().cast(), src.len, dst.capacity()) })
    }
    pub fn launch_builder<'a>(&'a self, fun: &'a CudaFunction) -> LaunchArgs<'a> {
        LaunchArgs {
            stream: self,
            fun,
            args: Vec::new(),
            invalid: false,
        }
    }
}
pub struct LaunchConfig {
    pub grid_dim: (u32, u32, u32),
    pub block_dim: (u32, u32, u32),
    pub shared_mem_bytes: u32,
}
pub struct LaunchArgs<'a> {
    stream: &'a CudaStream,
    fun: &'a CudaFunction,
    args: Vec<*mut c_void>,
    invalid: bool,
}
pub trait PushKernelArg<T> {
    fn arg(&mut self, value: T) -> &mut Self;
}
macro_rules! kernel_scalar {
    ($($ty:ty),*) => {
        $(impl<'a> PushKernelArg<&'a $ty> for LaunchArgs<'a> {
            fn arg(&mut self, value: &'a $ty) -> &mut Self {
                self.args.push(ptr::from_ref(value).cast_mut().cast());
                self
            }
        })*
    }
}
kernel_scalar!(u32, u64, usize);

impl<'a, T: DeviceRepr> PushKernelArg<&'a CudaSlice<T>> for LaunchArgs<'a> {
    fn arg(&mut self, value: &'a CudaSlice<T>) -> &mut Self {
        self.invalid |= self.stream.context.raw != value.context.raw;
        self.args.push(ptr::from_ref(&value.raw).cast_mut().cast());
        self
    }
}
impl<'a, T: DeviceRepr> PushKernelArg<&'a mut CudaSlice<T>> for LaunchArgs<'a> {
    fn arg(&mut self, value: &'a mut CudaSlice<T>) -> &mut Self {
        self.arg(&*value)
    }
}
impl LaunchArgs<'_> {
    /// Caller matches all positional arguments, grid and shared memory to the compiled kernel ABI.
    pub unsafe fn launch(&mut self, cfg: LaunchConfig) -> Result<()> {
        if self.invalid || self.stream.context.raw != self.fun.module.context.raw {
            return Err(DriverError("kernel argument or module context differs", -1));
        }
        check_launch(self.fun.kind, &cfg, self.args.len())?;
        self.stream.context.bind()?;
        let (gx, gy, gz) = cfg.grid_dim;
        let (bx, by, bz) = cfg.block_dim;
        check(
            "cuLaunchKernel",
            cuLaunchKernel(
                self.fun.raw,
                gx,
                gy,
                gz,
                bx,
                by,
                bz,
                cfg.shared_mem_bytes,
                ptr::null_mut(),
                self.args.as_mut_ptr(),
                ptr::null_mut(),
            ),
        )?;
        check("cuCtxSynchronize", cuCtxSynchronize())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_only_pinned_sm89_executable_cuda_elf() -> Result<()> {
        for mut image in [
            include_bytes!(env!("P4_QUAL_CUBIN")).to_vec(),
            include_bytes!(env!("LEXICAL_CUBIN")).to_vec(),
            include_bytes!(env!("SOURCE_ENTRY_CUBIN")).to_vec(),
        ] {
            check_cubin(&image)?;
            assert!(check_cubin(&image[..63]).is_err());
            image[49] = 86;
            assert!(check_cubin(&image).is_err());
            image[49] = 89;
            image[16] = 1;
            assert!(check_cubin(&image).is_err());
            assert!(check_cubin(b".version 8.0").is_err());
            image[16] = 2;
            image[64] ^= 1;
            assert!(check_cubin(&image).is_err());
        }
        Ok(())
    }

    #[test]
    fn refuses_extra_kernel_and_wrong_launch_shape() -> Result<()> {
        let entries = [
            (Image::P4, "p4_parity_batch_kernel", Kernel::Prior),
            (Image::Lexical, "lexical_capture", Kernel::Capture),
            (Image::Lexical, "lexical_fit", Kernel::Fit),
            (Image::Lexical, "lexical_evaluate", Kernel::Evaluate),
            (
                Image::Source,
                "source_entry_evaluate",
                Kernel::SourceEvaluate,
            ),
        ];
        for &(image, name, expected) in &entries {
            assert_eq!(kernel(image, name)?, expected);
            for &other in &[Image::P4, Image::Lexical, Image::Source] {
                if other != image {
                    assert!(kernel(other, name).is_err());
                }
            }
        }
        assert!(kernel(Image::P4, "p4_bar_a_windows_kernel").is_err());
        assert!(kernel(Image::P4, "lexical_fit").is_err());
        assert!(kernel(Image::Source, "source_entry_fit").is_err());
        let mut cfg = LaunchConfig {
            grid_dim: (64, 1, 1),
            block_dim: (256, 1, 1),
            shared_mem_bytes: 0,
        };
        check_launch(Kernel::Prior, &cfg, 41)?;
        assert!(check_launch(Kernel::Prior, &cfg, 40).is_err());
        cfg.shared_mem_bytes = 1;
        assert!(check_launch(Kernel::Prior, &cfg, 41).is_err());
        cfg.shared_mem_bytes = 0;
        cfg.block_dim = (128, 1, 1);
        assert!(check_launch(Kernel::Prior, &cfg, 41).is_err());
        cfg.block_dim = (256, 1, 1);
        cfg.grid_dim = (65, 1, 1);
        assert!(check_launch(Kernel::Prior, &cfg, 41).is_err());
        let capture = LaunchConfig {
            grid_dim: (6, 1, 1),
            block_dim: (128, 1, 1),
            shared_mem_bytes: 0,
        };
        check_launch(Kernel::Capture, &capture, 5)?;
        assert!(check_launch(
            Kernel::Capture,
            &LaunchConfig {
                grid_dim: (7, 1, 1),
                ..capture
            },
            5
        )
        .is_err());
        let evaluate = LaunchConfig {
            grid_dim: (670, 1, 1),
            ..capture
        };
        check_launch(Kernel::Evaluate, &evaluate, 10)?;
        assert!(check_launch(
            Kernel::Evaluate,
            &LaunchConfig {
                grid_dim: (671, 1, 1),
                ..evaluate
            },
            10
        )
        .is_err());
        Ok(())
    }
}
