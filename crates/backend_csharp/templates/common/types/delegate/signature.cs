{%- if uses_ffi_bool -%}
/// For Rust ffi::Bool values, only byte 1 means true. Use byte 0 for false.
{% endif -%}
[UnmanagedFunctionPointer(CallingConvention.Cdecl)]
{%- if returns_bool %}
[return: MarshalAs(UnmanagedType.U1)]
{%- endif %}
{{ visibility }} delegate {{ rval }} {{ name }}({% for arg in args %}{{ arg.native_type }} {{ arg.name }}{% if not loop.last %}, {% endif %}{% endfor %});
