use crate::java2rust::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::ast::body::parameter::Parameter;
use javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;

/// /// A record's header component, printed as a struct field: `record P(int a)` has no
/// /// `FieldDeclaration` for `a`, javaparser keeps the components in
/// /// {@link RecordDeclaration.getParameters} (its own docs: "to access these non-static
/// /// field declarations, use getParameters()") while {@link RustItem.fields} is filled from
/// /// the body's declarations. The stand-in declarator supplies the field name the way
/// /// {@link BaseFieldInfo}'s does; {@link analyze} reads the type from the component node
/// /// itself, which is inside the parsed unit and therefore still resolves.
pub trait ComponentFieldInfo: FieldInfo {}

pub struct ComponentFieldInfo {
	base: FieldInfo,
	component: Parameter,
}

impl FieldInfo for ComponentFieldInfo {
	fn analyze(&mut self, transpiler: &JavaTranspiler) { self.base.rust_type = transpiler.typeMapper.describe(&self.component.get_type()) }
	/// /// Whether this field carries a Java initializer that becomes a Rust field default.
	fn has_default(&self) -> bool { self.base.java.get_initializer().isPresent() }
	fn default_value(&self, transpiler: &JavaTranspiler) -> String { FieldInfo::java_default(&transpiler.typeMapper.describe(&self.component.get_type())) }
	/// /// A Rust struct field with its Java initializer, when present.
	fn struct_field(&self) -> String {
		let r#type: String = if self.base.rust_type != null { self.base.rust_type } else { self.base.java.get_type().to_string()? };
		return "%s: %s%s".formatted(self.base.name, r#type, if self.base.rust_initializer == null { "" } else { " = " + self.base.rust_initializer });
	}
	/// /// A bare field declaration, used in places that do not support struct field defaults.
	fn to_string(&self) -> String {
		let r#type: String = if self.base.rust_type != null { self.base.rust_type } else { self.base.java.get_type().to_string()? };
		return "%s: %s".formatted(self.base.name, r#type);
	}
}

impl ComponentFieldInfo for ComponentFieldInfo {

}

impl ComponentFieldInfo {
	fn new(component: &Parameter) -> ComponentFieldInfo {
		let mut self_ = ComponentFieldInfo {
			base: FieldInfo::new(VariableDeclarator::new(&component.get_type().clone(), &component.get_name_as_string())),
			component: null,
		};

		self_.component = component;
		self_
	}
}