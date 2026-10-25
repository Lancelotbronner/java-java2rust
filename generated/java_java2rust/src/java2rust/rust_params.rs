use javaparser_core::com::github::javaparser::ast::body::Parameter;
use commons_lang3::org::jspecify::annotations::Nullable;
use java::util::Collections;
use java::util::List;
use java::util::Objects;
use java::util::StringJoiner;

pub struct RustParams {
	params: Vec<java2rust::rust_param::RustParam>,
	self_: /* Java */ java2rust::RustSelf /**/,
	cache: String,
}

impl RustParams {
	pub static EMPTY: java2rust::rust_params::RustParams = RustParams::new(null, &Collections::emptyList());

	pub fn new(self_: &/* Java */ java2rust::RustSelf /**/, java: Vec<com::github::javaparser::ast::body::parameter::Parameter>) -> java2rust::rust_params::RustParams {
		self.self = self_;
		self.params = java.stream().map(RustParam::new).toList();
	}

	pub fn analyze(&mut self, transpiler: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		for param in self.params {
			param.analyze(transpiler)?;
		}
		self.cache = self.to_rust();
	}

	fn to_rust(&self) -> String {
		let params: StringJoiner = StringJoiner::new(", ", "(", ")");
		if self.self_ != null {
			params.add(&self.self_.template());
		}
		for param in self.params {
			params.add(&param.to_string());
		}
		return params.toString();
	}

	pub fn is_mut_self(&self) -> bool {
		if self.self_ == null {
			return false;
		}
		return self.self_.isMut();
	}

	pub fn mutate_self(&mut self) {
		if self.self_ == null {
			return;
		}
		self.self_ = self.self_.mut().get();
	}

	pub fn java(&self, name: String) -> java2rust::rust_param::RustParam {
		return self.params.stream().filter(|p| Objects::equals(&p.java.get_name_as_string(), name)).findFirst().orElse(null);
	}

	pub fn java(&self, parameter: &com::github::javaparser::ast::body::parameter::Parameter) -> java2rust::rust_param::RustParam {
		return self.params.stream().filter(|p| p.java == parameter).findFirst().orElse(null);
	}

	pub fn to_string(&mut self) -> String {
		if self.cache == null {
			self.cache = self.to_rust();
		}
		return self.cache;
	}
}