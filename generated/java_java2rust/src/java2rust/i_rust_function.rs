use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
use commons_lang3::org::jspecify::annotations::NonNull;
use java::util::Set;

pub trait IRustFunction {
	fn item(&self) -> java2rust::rust_item::RustItem;

	fn params(&self) -> java2rust::rust_params::RustParams;

	fn calls(&self) -> java2rust::rust_calls::RustCalls;

	fn thrown(&self) -> HashSet<com::github::javaparser::resolution::types::resolved_type::ResolvedType>;

	fn analyze(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler, item: &java2rust::rust_item::RustItem);
}