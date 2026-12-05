use crate::java2rust::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use javaparser_core::com::github::javaparser::ast::r#type::r#type::Type;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
// use org::jspecify::annotations::NonNull;  // no such package in this run
// use org::jspecify::annotations::Nullable;  // no such package in this run

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct TypeMapper {
	registry: NameRegistry,
	diagnostics: Diagnostics,
}

impl TypeMapper {
	pub fn describe(&self, r#type: &Type) -> String {
		if r#type.is_void_type() {
			return "()";
		}
		let module: RustPackage = RustData::unit_module(r#type)?;
		let r0 = 'try0: {
			let ty: ResolvedType = r#type.resolve();
			if ty != null && r#type.is_class_or_interface_type() && ty.is_reference_type() {
				return self.type_name(&match ty.as_reference_type() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				}, &match r#type.as_class_or_interface_type() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				}, module);
			}
			if ty != null {
				return self.describe(ty, module);
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<RuntimeException>(e) || java::lang::instance_of::<StackOverflowError>(e) => {
				self.diagnostics.error(&"Couldn't describe type '%s': %s".formatted(r#type, &Diagnostics::reason(e)), r#type);
			},
			Err(_) => (),
			Ok(_) => (),
		}
		// keeps the marker every other unknown type prints.
		return "/* Java */ %s".formatted(r#type);
	}

	pub fn describe(&self, ty: &ResolvedType) -> String {
		return self.describe(ty, null);
	}

	pub fn describe(&self, ty: &ResolvedType, module: &RustPackage) -> String {
		if ty.is_primitive() {
			match ty.as_primitive()? {
				ResolvedPrimitiveType::Byte => "i8",
				ResolvedPrimitiveType::Short => "i16",
				ResolvedPrimitiveType::Char => "u16",
				ResolvedPrimitiveType::Int => "i32",
				ResolvedPrimitiveType::Long => "i64",
				ResolvedPrimitiveType::Boolean => "bool",
				ResolvedPrimitiveType::Float => "f32",
				ResolvedPrimitiveType::Double => "f64",
			}
		}
		if ty.is_array() {
			return "&[%s]".formatted(&self.describe(&ty.as_array_type()?.get_component_type(), module));
		}
		if ty.is_reference_type() {
			return self.type_name(&ty.as_reference_type()?, module);
		}
		if ty.is_type_variable() {
			return ty.as_type_variable()?.describe();
		}
		return Err(UnsupportedOperationException::new("Unknown ResolvedType " + ty));
	}

	pub fn type_name(&self, r#ref: &ResolvedReferenceType) -> String {
		return self.type_name(r#ref, null);
	}

	/// /// Uses a simple Rust name only when this source unit's package or imports make the Java type
	/// /// visible; otherwise retains its registered or D-JDK path.
	pub fn type_name(&self, r#ref: &ResolvedReferenceType, module: &RustPackage) -> String {
		let declaration: ResolvedReferenceTypeDeclaration = r#ref.get_type_declaration().orElse(null);
		let id: String = r#ref.get_id();
		let qualified_name: String = r#ref.get_qualified_name();
		let package_name: String = if declaration == null { TypeMapper::package_name(qualified_name) } else { declaration.get_package_name() };
		let simple_name: String = if declaration == null { TypeMapper::simple_name(qualified_name) } else { declaration.get_name() };
		return self.type_name(id, qualified_name, package_name, simple_name, module);
	}

	/// /// A type written without a scope is already visible under Java's package/import rules; a
	/// /// scoped type is shortened only when this source unit's package or imports make it visible.
	pub fn type_name(&self, r#ref: &ResolvedReferenceType, source: &ClassOrInterfaceType, module: &RustPackage) -> String {
		let declaration: ResolvedReferenceTypeDeclaration = r#ref.get_type_declaration().orElse(null);
		let package_name: String = if declaration == null { TypeMapper::package_name(&r#ref.get_qualified_name()) } else { declaration.get_package_name() };
		let imported: bool = module != null && module.imports_type(&r#ref.get_id(), &r#ref.get_qualified_name(), package_name);
		if source.get_scope().isEmpty() || imported {
			return Java2Rust::escape_keyword(&source.get_name_as_string());
		}
		return self.type_name(r#ref, module);
	}

	/// /// D-T12-2: true when the target type of an anonymous class is an
	/// /// interface with exactly one abstract (non-static) method — the
	/// /// expression prints as a Rust closure.
	pub fn is_sam(&self, r#type: &Type) -> bool {
		if r#type == null {
			return false;
		}
		let r0 = 'try0: {
			let ty: ResolvedType = r#type.resolve();
			if ty.is_reference_type() {
				let decl: ResolvedReferenceTypeDeclaration = match ty.as_reference_type() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				}.get_type_declaration().orElse(null);
				if java::lang::instance_of::<ResolvedInterfaceDeclaration>(decl) {
					// Abstract = declared, not static, not default.
					let abstracts: i64 = iface.get_declared_methods().stream().filter(|m| !m.is_static() && !m.is_default_method()).count();
					return abstracts == 1;
				}
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(t) if java::lang::instance_of::<RuntimeException>(t) || java::lang::instance_of::<StackOverflowError>(t) => {
				self.diagnostics.error(&"Cannot tell whether this type has a single abstract method: %s".formatted(&Diagnostics::reason(t)), r#type);
			},
			Err(_) => (),
			Ok(_) => (),
		}
		return false;
	}

	/// /// Returns true if a reference type should be printed with a leading `&`
	/// /// in a method parameter. Primitives are passed by value; every reference type —
	/// /// JDK classes included — is passed by reference.
	pub fn needs_ref(&self, ty: &ResolvedType) -> bool {
		return ty.is_reference_type();
	}

	pub fn describe(&self, ty: &ResolvedReferenceTypeDeclaration) -> String {
		return self.describe(ty, null);
	}

	pub fn describe(&self, ty: &ResolvedReferenceTypeDeclaration, module: &RustPackage) -> String {
		let id: String = ty.get_id();
		return self.type_name(id, &ty.get_qualified_name(), &ty.get_package_name(), &ty.get_name(), module);
	}

	fn type_name(&self, id: &String, qualified_name: &String, package_name: &String, simple_name: &String, module: &RustPackage) -> String {
		if module != null && module.imports_type(id, qualified_name, package_name) {
			return Java2Rust::escape_keyword(simple_name);
		}
		if java::lang::instance_of::<String>(self.registry.name_of(id)) {
			return name;
		}
		if self.is_jdk(id) {
			// java::util::Map::Entry).
			return id.replace(".", "::");
		}
		self.diagnostics.error(&"Unknown identifier (not related to type solving) '%s'".formatted(id));
		// syntax as the D-JDK branch above.
		return "/* Java */ %s".formatted(&id.replace(".", "::"));
	}

	fn package_name(qualified_name: &String) -> String {
		let last_dot: i32 = qualified_name.lastIndexOf('.');
		return if last_dot < 0 { "" } else { qualified_name.substring(0, last_dot) };
	}

	fn simple_name(qualified_name: &String) -> String {
		let last_dot: i32 = qualified_name.lastIndexOf('.');
		return qualified_name.substring(last_dot + 1);
	}

	/// /// D-JDK: whether a binary name belongs to the JDK (the assumed `java` crate) rather than
	/// /// to the sources being transpiled.
	pub fn is_jdk(&self, id: &String) -> bool {
		return id.startsWith("java.") || id.startsWith("javax.");
	}
}