use javaparser_core::com::github::javaparser::ast::body::parameter::Parameter;
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::util::Collections;
use java::util::List;
use java::util::Objects;
use java::util::StringJoiner;

pub struct RustParams {
	params: java::util::List,
	r#self: crate::java2rust::rust_self::RustSelf,
	cache: java::lang::String,
}

impl RustParams {
	pub fn new(r#self: &crate::java2rust::rust_self::RustSelf, java: &java::util::List) -> crate::java2rust::rust_params::RustParams {
		let mut self_ = RustParams {
			params: null,
			r#self: null,
			cache: null,
		};

		self_.self = r#self;
		self_.params = java.stream().map(RustParam::new).toList();
		self_
	}

	pub fn analyze(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		for param in self.params {
			param.analyze(transpiler);
		}
		self.cache = self.to_rust();
	}

	fn to_rust(&self) -> java::lang::String {
		let params: StringJoiner = StringJoiner::new(", ", "(", ")");
		if self.r#self != null {
			params.add(&self.r#self.template());
		}
		for param in self.params {
			params.add(&param.to_string());
		}
		return params.toString();
	}

	pub fn is_mut_self(&self) -> bool {
		if self.r#self == null {
			return false;
		}
		return self.r#self.isMut();
	}

	pub fn mutate_self(&mut self) {
		if self.r#self == null {
			return;
		}
		self.r#self = self.r#self.mut().get();
		// The rendered parameter list has to pick the new `self` up.
		self.cache = null;
	}

	/// /// The declared parameter count — a call's arity, for matching it against a
	/// /// candidate member (see {@link RustVisitor.propagates}).
	pub fn size(&self) -> i32 {
		return self.params.size();
	}

	pub fn java(&self, name: &java::lang::String) -> crate::java2rust::rust_param::RustParam {
		return self.params.stream().filter(|p| Objects::equals(&p.java.get_name_as_string(), name)).findFirst().orElse(null);
	}

	pub fn java(&self, parameter: &javaparser_core::com::github::javaparser::ast::body::parameter::Parameter) -> crate::java2rust::rust_param::RustParam {
		return self.params.stream().filter(|p| p.java == parameter).findFirst().orElse(null);
	}

	pub fn to_string(&mut self) -> java::lang::String {
		if self.cache == null {
			self.cache = self.to_rust();
		}
		return self.cache;
	}
}

pub static EMPTY: crate::java2rust::rust_params::RustParams = RustParams::new(null, &Collections::emptyList());