semantic_macros::make_record!("@PROC_MARKER@");
include!(concat!(env!("OUT_DIR"), "/built.rs"));

pub fn use_generated(record: &MacroGenerated) -> usize {
    record.generated_value()
}

pub fn use_build_generated(_: &BuildGenerated) {}
