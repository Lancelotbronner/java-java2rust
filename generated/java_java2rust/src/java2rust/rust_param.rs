use javaparser_core::com::github::javaparser::ast::body::Parameter;

pub struct RustParam {
	java: com::github::javaparser::ast::body::parameter::Parameter,
	is_mutable: bool,
	name: String,
	type_: String,
	needs_ref: bool,
	is_array: bool,
	is_var_args: bool,
	cache: String,
}

impl RustParam {
	pub fn new(java: &com::github::javaparser::ast::body::parameter::Parameter) -> java2rust::rust_param::RustParam {
		self.java = java;
		self.name = Java2Rust::escape_keyword(&Java2Rust::camel_case_to_snake_case(&java.get_name_as_string()));
		self.is_var_args = java.is_var_args();
	}

	pub fn analyze(&mut self, transpiler: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		if self.is_var_args {
			// A varargs parameter `T... xs` is a slice of the component type.
			self.type_ = format!("&[{a0 = transpiler.describe(&self.java.get_type())?}]");
		} else {
			self.type_ = transpiler.describe(&self.java.get_type())?;
		}
		self.needs_ref = transpiler.needs_ref(&self.java.get_type().resolve())?;
		self.is_array = self.java.get_type().is_array_type() || self.is_var_args;
		self.cache = self.to_rust();
	}

	fn to_rust(&self) -> String {
		let sb: StringBuilder = StringBuilder::new();
		if self.is_array {
			// describe(int[]) returns &[T]; for mutable, transform to &mut [T]
			let ref_type: String = if (self.is_mutable && self.type_.startsWith("&")) { format!("&mut {a0 = self.type_.substring(1)}") } else { self.type_ };
			sb.append(self.name).append(": ").append(ref_type);
		} else if self.needs_ref {
			// Non-array reference types: name: &Type or name: &mut Type
			sb.append(self.name).append(": ");
			if self.is_mutable {
				sb.append("&mut ");
			}else {sb.append("&");
			}
			sb.append(self.type_);
		} else {
			// Value types (primitives, JDK-mapped): mut name: Type
			if self.is_mutable {
				sb.append("mut ");
			}
			sb.append(self.name).append(": ").append(self.type_);
		}
		return sb.toString();
	}

	pub fn to_string(&mut self) -> String {
		if self.cache == null {
			self.cache = self.to_rust();
		}
		return self.cache;
	}
}