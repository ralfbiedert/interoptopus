use interoptopus::ffi;
use interoptopus::lang::function::FunctionInfo;

/// Read a value through a caller-owned pointer.
///
/// # Safety
/// `input` must point to an initialized, readable `u32` for this call.
#[must_use]
#[ffi]
pub unsafe fn read_value(input: *const u32) -> u32 {
    // SAFETY: The caller supplies the readable pointer required by the contract.
    unsafe { *input }
}

#[test]
fn documented_unsafe_export_is_callable() {
    let input = 42;
    // SAFETY: input remains initialized and readable for this call.
    assert_eq!(unsafe { read_value(&raw const input) }, 42);
}

#[test]
fn inventory_retains_function_documentation() {
    let docs = <read_value as FunctionInfo>::function().docs.lines.join("\n");
    assert!(docs.contains("Read a value through a caller-owned pointer."));
    assert!(docs.contains("# Safety"));
    assert!(docs.contains("initialized, readable"));
}
