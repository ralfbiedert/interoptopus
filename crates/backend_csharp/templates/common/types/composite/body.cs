{%- if is_scalar -%}
[NativeMarshalling(typeof(Marshaller))]
{% else -%}
[NativeMarshalling(typeof(MarshallerMeta))]
{% endif -%}
{{ visibility }} partial {{ struct_or_class }} {{ name }}{% if is_disposable %} : IDisposable{% endif %}
{
{%- if is_scalar %}
    {{ _fns_decorators_all | indent }}
    {{ _fns_decorators_internal | indent }}
    internal static {{ name }} FromUnmanaged({{ scalar_type }} unmanaged)
    {
        var _managed = default({{ name }});
        _managed.{{ scalar_field_name }} = {{ scalar_field_from_unmanaged }};
        return _managed;
    }

    {{ _fns_decorators_all | indent }}
    {{ _fns_decorators_internal | indent }}
    internal {{ scalar_type }} ToUnmanaged() => {{ scalar_field_to_unmanaged }};

    {{ _fns_decorators_all | indent }}
    {{ _fns_decorators_internal | indent }}
    internal {{ scalar_type }} AsUnmanaged() => {{ scalar_field_as_unmanaged }};
{%- else %}
    {{ unmanaged | indent }}

    {{ to_unmanaged | indent }}

    {{ as_unmanaged | indent }}
{%- endif %}
{% if is_disposable %}
    public void Dispose()
    {
        {%- for field in disposable_fields %}
        {{ field.name }}?.Dispose();
        {%- endfor %}
    }
{% endif %}
    {{ _fns_decorators_all | indent }}
    public override string ToString()
    {
        return "{{name}} { ... }";
    }

{%- if is_scalar %}
    [CustomMarshaller(typeof({{ name }}), MarshalMode.Default, typeof(Marshaller))]
    internal static class Marshaller
    {
        public static {{ scalar_type }} ConvertToUnmanaged({{ name }} managed) => managed.ToUnmanaged();
        public static {{ name }} ConvertToManaged({{ scalar_type }} unmanaged) => FromUnmanaged(unmanaged);
    }
{%- else %}
    [CustomMarshaller(typeof({{ name }}), MarshalMode.Default, typeof(Marshaller))]
    private struct MarshallerMeta { }
    internal ref struct Marshaller
    {
        private {{ name }} _managed;
        private Unmanaged _unmanaged;

        {{ _fns_decorators_all | indent(width = 8) }}
        public Marshaller({{ name }} managed) { _managed = managed; }

        {{ _fns_decorators_all | indent(width = 8) }}
        public Marshaller(Unmanaged unmanaged) { _unmanaged = unmanaged; }

        {{ _fns_decorators_all | indent(width = 8) }}
        public void FromManaged({{ name }} managed) { _managed = managed; }

        {{ _fns_decorators_all | indent(width = 8) }}
        public void FromUnmanaged(Unmanaged unmanaged) { _unmanaged = unmanaged; }

        {{ _fns_decorators_all | indent(width = 8) }}
        public Unmanaged ToUnmanaged() { return _managed.{{ marshaller_to_unmanaged }}(); }

        {{ _fns_decorators_all | indent(width = 8) }}
        public {{ name }} ToManaged() { return _unmanaged.{{ marshaller_to_managed }}(); }

        {{ _fns_decorators_all | indent(width = 8) }}
        public void Free() {}
    }
{%- endif %}

}
