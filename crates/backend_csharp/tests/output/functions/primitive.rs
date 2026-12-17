use interoptopus::{callback, ffi, function};

#[ffi(export = unique)]
pub fn sum_u32(a: u32, b: u32) -> u32 {
    a + b
}

#[test]
fn basic() {
    test_output!("Interop.cs", [function!(sum_u32)]);
}

#[ffi]
#[derive(Copy, Clone)]
pub enum ScalarEnum {
    Zero,
    One,
    Two,
}

#[ffi(transparent)]
#[derive(Copy, Clone)]
pub struct ScalarF32(pub f32);

#[ffi(transparent)]
#[derive(Copy, Clone)]
pub struct ScalarByte(pub u8);

#[ffi(transparent)]
#[derive(Copy, Clone)]
pub struct NestedScalarByte(pub ScalarByte);

#[ffi]
#[derive(Copy, Clone)]
pub struct InnerStruct(pub u8);

#[ffi(transparent)]
#[derive(Copy, Clone)]
pub struct TransparentStruct(pub InnerStruct);

callback!(ScalarCallback(b: ffi::Bool, p: bool, e: ScalarEnum, f: ScalarF32, n: NestedScalarByte) -> ScalarEnum);

interoptopus::plugin!(ScalarAbiPlugin {
    fn invert(value: ffi::Bool) -> ffi::Bool;
    fn invert_primitive(value: bool) -> bool;
    fn step_enum(value: ScalarEnum) -> ScalarEnum;
    fn scale_f32(value: ScalarF32) -> ScalarF32;
    fn register(callback: ScalarCallback);
    async fn async_enum(value: ScalarEnum) -> ScalarEnum;
});

#[ffi(export = unique)]
pub fn with_primitive_bool_and_cb(cb: ScalarCallback, flag: bool, t: TransparentStruct) -> bool {
    let _ = (cb, t);
    !flag
}

#[test]
fn scalar_abi_dotnet_plugin() {
    use interoptopus::lang::plugin::PluginInfo;
    use interoptopus_csharp::DotnetLibrary;
    use interoptopus_csharp::dispatch::Dispatch;

    let files = DotnetLibrary::builder(ScalarAbiPlugin::inventory())
        .dispatch(Dispatch::plugin_defaults_with("My.Company"))
        .build()
        .process()
        .unwrap();
    let common = files.buffer("Interop.Common.cs").unwrap();
    let plugin = files.buffer("Interop.Plugin.cs").unwrap();
    let api = files.buffer("Interop.User.cs").unwrap();

    // Named callback native delegate uses scalars, managed delegate keeps wrapper types.
    assert!(api.contains("delegate byte ScalarCallbackNative(byte b, byte p, byte e, float f, byte n, IntPtr callback_data)"), "api:\n{api}");
    assert!(api.contains("delegate ScalarEnum ScalarCallbackDelegate(Bool b, Bool p, ScalarEnum e, ScalarF32 f, NestedScalarByte n)"), "api:\n{api}");
    assert!(common.contains("[NativeMarshalling(typeof(Bool.Marshaller))]"), "common:\n{common}");

    // UnmanagedCallersOnly trampolines use scalars, user interface keeps managed types.
    assert!(plugin.contains("static byte invert(byte value)"), "plugin:\n{plugin}");
    assert!(plugin.contains("static byte invert_primitive(byte value)"), "plugin:\n{plugin}");
    assert!(plugin.contains("static byte step_enum(byte value)"), "plugin:\n{plugin}");
    assert!(plugin.contains("static float scale_f32(float value)"), "plugin:\n{plugin}");
    assert!(plugin.contains("static unsafe TaskHandle async_enum(byte value, AsyncCallbackCommonNative cb)"), "plugin:\n{plugin}");
    assert!(plugin.contains("Plugin.InvertPrimitive(Bool.FromUnmanaged(value)).ToPrimitive()"), "plugin:\n{plugin}");
    assert!(api.contains("static abstract Bool Invert(Bool value)"), "api:\n{api}");
    assert!(api.contains("static abstract ScalarEnum StepEnum(ScalarEnum value)"), "api:\n{api}");
    assert!(api.contains("static abstract ScalarF32 ScaleF32(ScalarF32 value)"), "api:\n{api}");
}

#[test]
fn scalar_abi_rust_library() {
    use interoptopus::inventory::RustInventory;
    use interoptopus_csharp::RustLibrary;

    let inv = RustInventory::new().register(function!(with_primitive_bool_and_cb)).validate();
    let files = RustLibrary::builder(inv).build().process().unwrap();
    let code = files.buffer("Interop.cs").unwrap();

    // LibraryImport normalizes primitive Rust bool via Bool.PrimitiveMarshaller.
    assert!(code.contains("(ScalarCallback cb, [MarshalUsing(typeof(Bool.PrimitiveMarshaller))] Bool flag, TransparentStruct t);"), "code:\n{code}");
    // Managed overload wrapper must NOT leak [MarshalUsing] onto non-LibraryImport methods.
    assert!(code.contains("(ScalarCallbackDelegate cb, Bool flag, TransparentStruct t)"), "code:\n{code}");

    // Scalar-backed types use stateless Marshaller without nested Unmanaged struct.
    assert!(code.contains("[CustomMarshaller(typeof(ScalarEnum), MarshalMode.Default, typeof(Marshaller))]"), "code:\n{code}");
    assert!(code.contains("[CustomMarshaller(typeof(ScalarF32), MarshalMode.Default, typeof(Marshaller))]"), "code:\n{code}");
    assert!(code.contains("[CustomMarshaller(typeof(NestedScalarByte), MarshalMode.Default, typeof(Marshaller))]"), "code:\n{code}");

    // Non-scalar #[ffi(transparent)] wrapping a #[repr(C)] struct keeps struct Unmanaged.
    assert!(code.contains("[CustomMarshaller(typeof(TransparentStruct), MarshalMode.Default, typeof(Marshaller))]\n    private struct MarshallerMeta"), "code:\n{code}");
}
