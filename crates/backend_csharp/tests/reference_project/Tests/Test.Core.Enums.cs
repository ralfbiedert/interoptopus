using My.Company;
using My.Company.Common;
using Xunit;
using Interop = My.Company.Interop;

public class TestEnums
{
    [Fact]
    public void enum1()
    {
        Interop.enums_1(EnumPayload.A);
        Interop.enums_1(EnumPayload.B(new Vec3f32 { x = 0, y = 0, z = 0 }));
        Interop.enums_1(EnumPayload.C(123));
    }

    [Fact]
    public void enum2()
    {
        var v1 = new Vec3f32
        {
            x = 1.0f,
            y = 2.0f,
            z = 3.0f
        };

        var v2 = new Vec3f32
        {
            x = 2.0f,
            y = 4.0f,
            z = 6.0f
        };

        var r1 = Interop.enums_2(EnumPayload.A);
        var r2 = Interop.enums_2(EnumPayload.B(v1));
        var r3 = Interop.enums_2(EnumPayload.C(123));

        Assert.Equal(EnumPayload.A, r1);
        Assert.Equal(EnumPayload.B(v2), r2);
        Assert.Equal(EnumPayload.C(246), r3);
    }

    [Fact]
    public void enum3()
    {
        var v1 = new Vec3f32
        {
            x = 1.0f,
            y = 2.0f,
            z = 3.0f
        };

        var v2 = new Vec3f32
        {
            x = 2.0f,
            y = 4.0f,
            z = 6.0f
        };

        var e1 = EnumPayload.A;
        var e2 = EnumPayload.B(v1);
        var e3 = EnumPayload.C(123);

        Interop.enums_3(ref e1);
        Interop.enums_3(ref e2);
        Interop.enums_3(ref e3);

        Assert.Equal(EnumPayload.A, e1);
        Assert.Equal(v2, e2.AsB());
        Assert.Equal(246u, e3.AsC());
    }

    [Fact]
    public void enum4()
    {
        var a = "hello".Utf8();
        var b = "world".Utf8();
        var v = VecUtf8String.Empty();

        var l1 = new Layer1String
        {
            maybe_1 = OptionUtf8String.None,
            maybe_2 = v,
            maybe_3 = a.Clone()
        };
        var l2 = new Layer2String
        {
            layer_1 = l1,
            strings = new[]
            {
                a.Clone(),
                b.Clone()
            }.IntoVec(),
            vec = new Vec3f32 { x = 0, y = 0, z = 0 },
            the_enum = EnumPayload.A
        };
        using var l3 = Layer3String.B(l2);

        Assert.Equal("hello", Interop.enums_4(l3).String);
    }

    [Fact]
    public void enums_5()
    {
        Assert.Equal(EnumNegative.A, Interop.enums_5(EnumNegative.A));
        Assert.Equal(EnumNegative.B, Interop.enums_5(EnumNegative.B));
        Assert.Equal(EnumNegative.C, Interop.enums_5(EnumNegative.C));
    }

    [Fact]
    public void enums_unit_stack()
    {
        var pair = Interop.enums_unit_stack(1, 2, 3, 4, 5, 6, 7, 8, EnumDocumented.B, EnumDocumented.C);
        Assert.Equal(EnumDocumented.B, pair.x);
        Assert.Equal(EnumDocumented.C, pair.y);
    }

    [Fact]
    public void enums_unit_ref()
    {
        var e = EnumDocumented.B;
        var res = Interop.enums_unit_ref(ref e);
        Assert.Equal(EnumDocumented.C, e);
        Assert.Equal(EnumDocumented.C, res);
    }

    [Fact]
    public void enums_unit_slice()
    {
        using var slice = new[] { EnumDocumented.A, EnumDocumented.B, EnumDocumented.C }.Slice();
        var last = Interop.enums_unit_slice(slice);
        Assert.Equal(EnumDocumented.C, last);
    }
}