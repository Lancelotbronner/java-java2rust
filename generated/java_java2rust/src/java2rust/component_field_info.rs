use javaparser_core::com::github::javaparser::ast::body::parameter::Parameter;
use javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;

/// /// A record's header component, printed as a struct field: `record P(int a)` has no
/// /// `FieldDeclaration` for `a`, javaparser keeps the components in
/// /// {@link RecordDeclaration.getParameters} (its own docs: "to access these non-static
/// /// field declarations, use getParameters()") while {@link RustItem.fields} is filled from
/// /// the body's declarations. The stand-in declarator supplies the field name the way
/// /// {@link BaseFieldInfo}'s does; {@link analyze} reads the type from the component node
/// /// itself, which is inside the parsed unit and therefore still resolves.
pub trait ComponentFieldInfo: crate::java2rust::field_info::FieldInfo {}

pub struct ComponentFieldInfo {
	base: crate::java2rust::field_info::FieldInfo,
	component: javaparser_core::com::github::javaparser::ast::body::parameter::Parameter,
}

impl crate::java2rust::field_info::FieldInfo for ComponentFieldInfo {
	fn analyze(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) { self.base.rust_type = transpiler.typeMapper.describe(&self.component.get_type()) }
	fn default_value(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> java::lang::String { crate::java2rust::field_info::FieldInfo::java_default(&transpiler.typeMapper.describe(&self.component.get_type())) }
	/// /// A struct field is only `name: type`: a Rust field cannot carry a default value
	/// /// (`error[E0658]: default values on fields are experimental`). Its value lives in the
	/// /// constructor's struct literal instead - see {@link defaultValue}; a class with no
	/// /// constructor prints no literal, so its initializer lands nowhere.
	fn to_string(&self) -> java::lang::String {
		let r#type: String = if self.base.rust_type != null { self.base.rust_type } else { self.base.java.get_type().to_string()? };
		return "%s: %s".formatted(self.base.name, r#type);
	}
}

impl crate::java2rust::component_field_info::ComponentFieldInfo for ComponentFieldInfo {

}

impl ComponentFieldInfo {
	fn new(component: &javaparser_core::com::github::javaparser::ast::body::parameter::Parameter) -> crate::java2rust::component_field_info::ComponentFieldInfo {
		let mut self_ = ComponentFieldInfo {
			base: FieldInfo::new(VariableDeclarator::new(&component.get_type().clone(), &component.get_name_as_string())),
			component: null,
		};

		self_.component = component;
		self_
	}
}