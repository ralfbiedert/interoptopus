{%- if not is_managed_only -%}
{%- if is_scalar -%}
[NativeMarshalling(typeof(Marshaller))]
{% else -%}
[NativeMarshalling(typeof(MarshallerMeta))]
{% endif -%}
{% endif -%}
{{ visibility }} partial {{ struct_or_class }} {{ name }}{% if is_result or is_disposable %} : {% if is_result %}IResult<{{ result_ok_name }}, {{ result_err_name }}>{% if is_disposable %}, {% endif %}{% endif %}{% if is_disposable %}IDisposable{% endif %}{% endif %}
{
{%- if not is_managed_only %}
{%- if is_scalar %}
    {{ _fns_decorators_all | indent }}
    {{ _fns_decorators_internal | indent }}
    internal static {{ name }} FromUnmanaged({{ scalar_type }} unmanaged)
    {
        var _managed = new {{ name }}();
        _managed._variant = unmanaged;
        return _managed;
    }

    {{ _fns_decorators_all | indent }}
    {{ _fns_decorators_internal | indent }}
    internal {{ scalar_type }} ToUnmanaged() => _variant;

    {{ _fns_decorators_all | indent }}
    {{ _fns_decorators_internal | indent }}
    internal {{ scalar_type }} AsUnmanaged() => _variant;
{%- else %}
    {%- for item in unmanaged_variants %}
    {{ item | indent }}
    {% endfor %}

    {{ unmanaged | indent }}

    {{ to_unmanaged | indent }}

    {{ as_unmanaged | indent }}
{%- endif %}
{% endif %}
    {{ exception_for_variant | indent }}

    {{ ctors | indent }}
{% if from_call %}
    {{ from_call | indent }}
{% endif %}
    {{ to_string | indent }}
{% if result_has_unit_methods -%}
{% if result_ok_is_unit %}
    Unit IResult<{{ result_ok_name }}, {{ result_err_name }}>.AsOk()
    {
        AsOk();
        return Unit.Default;
    }
{% endif -%}
{% if result_err_is_unit %}
    Unit IResult<{{ result_ok_name }}, {{ result_err_name }}>.AsErr()
    {
        AsErr();
        return Unit.Default;
    }
{% endif -%}
{% endif %}
{% if is_disposable %}
    public void Dispose()
    {
        {%- for v in disposable_variants %}
        if (_variant == {{ v.tag }}) {{ v.name }}?.Dispose();
        {%- endfor %}
    }
{% endif -%}
{%- if not is_managed_only %}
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

{% endif -%}
}
