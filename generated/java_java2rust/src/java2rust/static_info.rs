use javaparser_core::com::github::javaparser::ast::body::FieldDeclaration;
use javaparser_core::com::github::javaparser::ast::body::VariableDeclarator;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedFieldDeclaration;

/// /// A static field, stored on its {@link VariableDeclarator} node.
pub struct StaticInfo {
	visibility: /* Java */ java2rust::RustVisibility /**/,
	name: String,
	id: String,
	java: com::github::javaparser::ast::body::variable_declarator::VariableDeclarator,
	resolved: com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration,
	rust_type: String,
	rust_initializer: String,
}

impl StaticInfo {
	fn new(field: &com::github::javaparser::ast::body::field_declaration::FieldDeclaration, declarator: &com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) /* thrown(java.lang.UnsupportedOperationException) */ -> java2rust::static_info::StaticInfo {
		self.visibility = RustVisibility::pub_(&field.is_public());
		self.name = declarator.get_name_as_string();
		//TODO: Pass other modifiers from FieldDeclaration
		self.java = declarator;
		self.resolved = declarator.resolve().as_field()?;
		self.rust_type = declarator.get_type_as_string();
		self.id = format!("{a0 = self.resolved.declaring_type().get_id()}.{a1 = declarator.get_name_as_string()}");
	}

	pub fn analyze(&mut self, transpiler: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		self.rustType = transpiler.typeMapper.describe(&self.resolved.get_type())?;
		if self.java.get_initializer().isPresent() {
			self.rustInitializer = transpiler.describe(&self.java.get_initializer().get());
		}
	}

	pub fn to_string(&self) -> String {
		let sb: StringBuilder = StringBuilder::new();
		sb.append(self.visibility);
		sb.append("static ");
		sb.append(self.name);
		sb.append(": ");
		sb.append(self.rust_type);
		if self.rust_initializer != null {
			sb.append(" = ");
			sb.append(self.rust_initializer);
		}
		sb.append(";");
		return sb.toString();
	}
}