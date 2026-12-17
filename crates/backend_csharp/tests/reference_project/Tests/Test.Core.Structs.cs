using System;
using My.Company;
using Xunit;

public class TestStructs
{
    [Fact]
    public void struct3()
    {
        var rval = Interop.struct3(new BoolField
        {
            val = true
        });

        Assert.True(rval.Is);
    }

    [Fact]
    public void struct1()
    {
        var x = new Tupled { field_0 = 5 };
        var result = Interop.struct1(x);
        Assert.Equal(10, result.field_0);
    }

    [Fact]
    public void struct2_with_ref()
    {
        var v = new Vec3f32 { x = 1.0f, y = 2.0f, z = 3.0f };
        var t = new Tupled { field_0 = 42 };
        var result = Interop.struct2(v, ref t);
        Assert.True(result.IsOk);
    }

    [Fact]
    public void struct2_with_null()
    {
        var v = new Vec3f32 { x = 1.0f, y = 2.0f, z = 3.0f };
        var result = Interop.struct2(v, IntPtr.Zero);
        Assert.True(result.IsOk);
    }

    [Fact]
    public void repr_transparent_f32()
    {
        var result = Interop.repr_transparent_f32(new TransparentF32 { field_0 = 2.5f });
        Assert.Equal(5.0f, result.field_0);
    }

    [Fact]
    public void repr_transparent_f32_ref()
    {
        var t = new TransparentF32 { field_0 = 2.5f };
        var result = Interop.repr_transparent_f32_ref(ref t);
        Assert.Equal(4.0f, t.field_0);
        Assert.Equal(4.0f, result.field_0);
    }

    [Fact]
    public void repr_transparent_byte_stack()
    {
        var pair = Interop.repr_transparent_byte_stack(
            1, 2, 3, 4, 5, 6, 7, 8,
            new TransparentByte { field_0 = 7 },
            new TransparentByte { field_0 = 9 });
        Assert.Equal((byte)7, pair.x.field_0);
        Assert.Equal((byte)9, pair.y.field_0);
    }

    [Fact]
    public void repr_transparent_bool()
    {
        var result = Interop.repr_transparent_bool(new TransparentBool { field_0 = true });
        Assert.False(result.field_0.Is);
    }

    [Fact]
    public void repr1()
    {
        var t = new Transparent { field_0 = new Tupled { field_0 = 42 } };
        var result = Interop.repr1(t, ref t);
        Assert.Equal((byte)42, result.field_0.field_0);
    }
}