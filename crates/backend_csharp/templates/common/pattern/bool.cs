[Serializable]
[StructLayout(LayoutKind.Sequential)]
[NativeMarshalling(typeof(Bool.Marshaller))]
{{ visibility }} partial struct Bool
{
    byte value;

    {{ _fns_decorators_all | indent }}
    {{ _fns_decorators_internal | indent }}
    internal byte ToUnmanaged() => value;

    {{ _fns_decorators_all | indent }}
    {{ _fns_decorators_internal | indent }}
    internal byte AsUnmanaged() => value;

    {{ _fns_decorators_all | indent }}
    {{ _fns_decorators_internal | indent }}
    internal byte ToPrimitive() => (byte)(Is ? 1 : 0);

    {{ _fns_decorators_all | indent }}
    {{ _fns_decorators_internal | indent }}
    internal static Bool FromUnmanaged(byte unmanaged) => new Bool { value = unmanaged };

    // Rust bool only permits 0 and 1, even when the value came from an ffi::Bool.
    [CustomMarshaller(typeof(Bool), MarshalMode.Default, typeof(PrimitiveMarshaller))]
    internal static class PrimitiveMarshaller
    {
        public static byte ConvertToUnmanaged(Bool managed) => managed.ToPrimitive();
        public static Bool ConvertToManaged(byte unmanaged) => FromUnmanaged(unmanaged);
    }

    // Rust passes Bool as a scalar u8. On Apple ARM64 a one-byte struct occupies a different stack slot.
    [CustomMarshaller(typeof(Bool), MarshalMode.Default, typeof(Marshaller))]
    internal static class Marshaller
    {
        public static byte ConvertToUnmanaged(Bool managed) => managed.ToUnmanaged();
        public static Bool ConvertToManaged(byte unmanaged) => FromUnmanaged(unmanaged);
    }
}

{{ visibility }} partial struct Bool
{
    public static readonly Bool True = new Bool { value = 1 };
    public static readonly Bool False = new Bool { value = 0 };

    public Bool(bool b)
    {
        value = (byte)(b ? 1 : 0);
    }

    public bool Is => value == 1;

    public static implicit operator Bool(bool b) => new Bool(b);
    public static implicit operator bool(Bool b) => b.Is;
}
