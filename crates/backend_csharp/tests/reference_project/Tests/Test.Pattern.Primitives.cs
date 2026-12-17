using My.Company.Common;
using Xunit;
using Interop = My.Company.Interop;

public class TestPatternPrimitives
{
    [Theory]
    [InlineData(false, true)]
    [InlineData(true, false)]
    public void pattern_ffi_bool_stack(bool x, bool y)
    {
        var pair = Interop.pattern_ffi_bool_stack(1, 2, 3, 4, 5, 6, 7, 8, x, y);
        Assert.Equal(x, pair.x.Is);
        Assert.Equal(y, pair.y.Is);
    }

    [Fact]
    public void pattern_ffi_bool_ref()
    {
        Bool b = true;
        var res = Interop.pattern_ffi_bool_ref(ref b);
        Assert.False(b.Is);
        Assert.False(res.Is);
    }

    [Fact]
    public void primitive_bool_ref()
    {
        Bool b = false;
        var res = Interop.primitive_bool_ref(ref b);
        Assert.True(b.Is);
        Assert.True(res.Is);
    }

    [Fact]
    public void pattern_ffi_bool()
    {
        Assert.Equal(Bool.False, Interop.pattern_ffi_bool(Bool.True));
        Assert.Equal(Bool.True, Interop.pattern_ffi_bool(Bool.False));
    }

    [Fact]
    public void pattern_ffi_cchar()
    {
        var c = (byte)'A';
        Assert.Equal(c, Interop.pattern_ffi_cchar(c));
    }

    [Fact]
    public void pattern_ascii_pointer_5()
    {
        var result = Interop.pattern_ascii_pointer_5("hello", 1);
        Assert.Equal((byte)'e', result);
    }
}