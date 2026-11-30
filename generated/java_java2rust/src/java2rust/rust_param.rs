use javaparser_core::com::github::javaparser::ast::body::parameter::Parameter;

pub struct RustParam {
	java: javaparser_core::com::github::javaparser::ast::body::parameter::Parameter,
	name: java::lang::String,
	is_var_args: bool,
	is_mutable: bool,
	r#type: java::lang::String,
	needs_ref: bool,
	is_array: bool,
	cache: java::lang::String,
}

impl RustParam {
	pub fn new(java: &javaparser_core::com::github::javaparser::ast::body::parameter::Parameter) -> crate::java2rust::rust_param::RustParam {
		let mut self_ = RustParam {
			java: null,
			name: null,
			is_var_args: false,
			is_mutable: false,
			r#type: null,
			needs_ref: false,
			is_array: false,
			cache: null,
		};

		self_.java = java;
		self_.name = Java2Rust::escape_keyword(&Java2Rust::camel_case_to_snake_case(&java.get_name_as_string()));
		self_.is_var_args = java.is_var_args();
		self_
	}

	pub fn analyze(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		if self.is_var_args {
			// A varargs parameter `T... xs` is a slice of the component type.
			self.r#type = "&[" + transpiler.typeMapper.describe(&self.java.get_type()) + "]";
		} else {
			self.r#type = transpiler.typeMapper.describe(&self.java.get_type());
		}
		self.needs_ref = transpiler.typeMapper.needs_ref(&self.java.get_type().resolve());
		self.is_array = self.java.get_type().is_array_type() || self.is_var_args;
		self.cache = self.to_rust();
	}

	fn to_rust(&self) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		if self.is_array {
			// describe(int[]) returns &[T]; for mutable, transform to &mut [T]
			let ref_type: String = if (self.is_mutable && self.r#type.startsWith("&")) { "&mut " + self.r#type.substring(1) } else { self.r#type };
			sb.append(self.name).append(": ").append(ref_type);
		} else if self.needs_ref {
			// Non-array reference types: name: &Type or name: &mut Type
			sb.append(self.name).append(": ");
			if self.is_mutable {
				sb.append("&mut ");
			}else {sb.append("&");
			}
			sb.append(self.r#type);
		} else {
			// Value types (primitives, JDK-mapped): mut name: Type
			if self.is_mutable {
				sb.append("mut ");
			}
			sb.append(self.name).append(": ").append(self.r#type);
		}
		return sb.toString();
	}

	pub fn to_string(&mut self) -> java::lang::String {
		if self.cache == null {
			self.cache = self.to_rust();
		}
		return self.cache;
	}
}