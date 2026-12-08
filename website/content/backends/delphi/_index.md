+++
title = "Delphi"
sort_by = "weight"
weight = 110
+++


This page shows how Interoptopus constructs look and are used from Delphi. For the Rust-side definitions see [Constructs](@/constructs/_index.md).

The Delphi backend is maintained by AccredoNZ in [interoptopus-delphi](https://github.com/AccredoNZ/interoptopus-delphi), independently of Interoptopus. It generates one Pascal unit with `cdecl` declarations and managed wrappers. [rust4delphi](https://github.com/AccredoNZ/rust4delphi) links the Rust code statically into Win32 and Win64 Delphi applications, so there is no Rust DLL to distribute.


## Generating Bindings

Add the backend to your binding generator:

```toml
[dependencies]
interoptopus = { version = "=0.16.7", features = ["macros"] }
interoptopus_delphi = "0.1.2"
interoptopus_delphi_types = "0.1.1"
```

Pass your inventory to `DelphiBackend`. By default, the generated unit matches the generator's compiled architecture.

```rust
use interoptopus_delphi::{DelphiBackend, DelphiConfig};

let mut config = DelphiConfig::default();
config.unit_name = "ZlibRs".into();
let bindings = DelphiBackend::new(config).generate(&ffi_inventory())?;
std::fs::write("ZlibRs.pas", bindings.unit)?;
```

The [zlib-rs example](https://github.com/AccredoNZ/interoptopus-delphi/tree/main/examples/zlib-rs-delphi) automates generation and the Delphi build for both targets.


## Functions

Each registered function becomes a Delphi function of the same name.

```rust
#[ffi]
pub fn zlib_compress_bound(input_len: usize) -> usize {
    zlib_rs::compress_bound(input_len)
}

#[ffi]
pub unsafe fn zlib_compress(input: *const u8, input_len: usize, output: *mut u8, output_cap: usize, written: *mut usize) -> i32 { ... }
```

```pascal
var
  Source, Compressed: TBytes;
  Written: NativeUInt;
begin
  Source := TEncoding.UTF8.GetBytes('Hello from Delphi and zlib-rs');
  SetLength(Compressed, zlib_compress_bound(Length(Source)));
  if zlib_compress(PRust_Byte(Source), Length(Source), PRust_Byte(Compressed), Length(Compressed), @Written) <> 0 then
    raise Exception.Create('Compression failed');
  SetLength(Compressed, Written);
end;
```

Pointers to primitives become `PRust_<Type>` aliases, for example `PRust_Byte` for `*const u8`.


## Types

### Primitives

| Rust | Delphi |
|---|---|
| `bool` | `Boolean` |
| `u8` / `i8` | `Byte` / `ShortInt` |
| `u16` / `i16` | `Word` / `SmallInt` |
| `u32` / `i32` | `Cardinal` / `Integer` |
| `u64` / `i64` | `UInt64` / `Int64` |
| `f32` / `f64` | `Single` / `Double` |
| `usize` / `isize` | `NativeUInt` / `NativeInt` |

### Structs and Enums

Structs become Delphi records with the same field names. Fieldless enums become Delphi enumerations. Enums with payloads become records with a `Tag` field and one field for each payload.


## Patterns

### Option and Result

`ffi::Option<T>` becomes a record with `Tag` and `Value`. A `Tag` of `0` is `Some`, and `1` is `None`.

`ffi::Result<T, E>` becomes a record with `Tag`, `OkValue` and `ErrValue`. The `Tag` values are `0` for `Ok`, `1` for `Err`, `2` for `Panic` and `3` for `Null`.

```pascal
var Value := my_function_returning_result();
if Value.Tag = 0 then
  Writeln(Value.OkValue)
else if Value.Tag = 1 then
  Writeln('Error ', Ord(Value.ErrValue));
```

### Strings and Vectors

Functions that take or return owned values use Delphi managed types. The wrapper copies each value across the boundary and releases the Rust allocation.

| Rust | Delphi |
|---|---|
| `ffi::String` | `UnicodeString` |
| `ffi::Vec<T>` | `TArray<T>` |
| `ffi::Slice<T>` / `ffi::SliceMut<T>` | `TArray<T>` |
| `ffi::Result<ffi::String, E>` | Record with `OkValue: UnicodeString` |

Vector and slice elements must have the same bitwise layout in Rust and Delphi. Owned elements, such as `ffi::String`, are not supported in vectors and slices. Use Wire types for nested managed data.

### Wire

`Wire<T>` values use Delphi managed types. The generated unit encodes and decodes them.

| Rust | Delphi |
|---|---|
| `String` | `UnicodeString` |
| `Vec<T>` | `TArray<T>` |
| `HashMap<K, V>` | `TDictionary<K, V>` |
| Struct | `TWire_<Name>` record |


## Services

Services become Delphi classes. Constructors retain their names in PascalCase and return a `Result` record. The object in `OkValue` owns the Rust instance. Free it to drop the Rust instance.

```rust
#[ffi(service)]
pub struct TestService {
    input: u32,
}

#[ffi]
impl TestService {
    pub fn create(input: u32) -> ffi::Result<Self, i32> {
        ffi::Ok(Self { input })
    }

    pub fn get_input(&self) -> u32 {
        self.input
    }
}
```

```pascal
var Created := TTestService.Create(42);
if Created.Tag <> 0 then
  raise Exception.Create('TestService.create failed');
var Service := Created.OkValue;
try
  Writeln(Service.GetInput);
finally
  Service.Free;
end;
```


## Limits

Async functions and async services are not supported. Wire map keys must have stable Delphi equality and hashing. Wrapped keys, such as `Option`, `Result`, `Vec` and map carriers, are rejected. The [acceptance coverage](https://github.com/AccredoNZ/interoptopus-delphi/blob/main/proof/README.md) lists the tested forms.
