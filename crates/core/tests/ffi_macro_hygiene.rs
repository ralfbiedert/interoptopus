use interoptopus::inventory::RustInventory;
use interoptopus::lang::function::FunctionInfo;

macro_rules! exported_function {
    ($name:ident, $unit:ident) => {
        #[must_use]
        #[interoptopus::ffi]
        pub fn $name(input: u32) -> u32 {
            input
        }

        #[interoptopus::ffi]
        pub fn $unit(_input: u32) {}
    };
}
exported_function!(macro_generated, macro_generated_unit);

#[test]
fn macro_generated_export_registers() {
    let mut inventory = RustInventory::new();
    <macro_generated as FunctionInfo>::register(&mut inventory);
    assert!(inventory.functions.contains_key(&<macro_generated as FunctionInfo>::id()));
    assert_eq!(macro_generated(73), 73);
}

#[test]
fn macro_generated_unit_export_registers() {
    let mut inventory = RustInventory::new();
    <macro_generated_unit as FunctionInfo>::register(&mut inventory);
    assert!(inventory.functions.contains_key(&<macro_generated_unit as FunctionInfo>::id()));
    macro_generated_unit(73);
}
