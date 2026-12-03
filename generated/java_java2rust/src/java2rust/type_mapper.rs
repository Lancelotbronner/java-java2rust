use javaparser_core::com::github::javaparser::ast::r#type::r#type::Type;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
// use org::jspecify::annotations::NonNull;  // no such package in this run
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::util::function::Supplier;

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct TypeMapper {
	registry: crate::java2rust::name_registry::NameRegistry,
	diagnostics: crate::java2rust::diagnostics::Diagnostics,
}

impl TypeMapper {
	pub fn describe(&self, r#type: &javaparser_core::com::github::javaparser::ast::r#type::r#type::Type) -> java::lang::String {
		if r#type.is_void_type() {
			return "()";
		}
		let r0 = 'try0: {
			let ty: ResolvedType = r#type.resolve();
			if ty != null {
				return self.describe(ty);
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

	pub fn describe(&self, ty: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> java::lang::String {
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
			return "&[%s]".formatted(&self.describe(&ty.as_array_type()?.get_component_type()));
		}
		if ty.is_reference_type() {
			let r#ref: ResolvedReferenceType = ty.as_reference_type()?;
			let id: String = r#ref.get_id();
			if java::lang::instance_of::<String>(self.registry.name_of(id)) {
				return name;
			}
			return self.describe_via_id(id, &r#ref.describe());
		}
		if ty.is_type_variable() {
			return ty.as_type_variable()?.describe();
		}
		return Err(UnsupportedOperationException::new("Unknown ResolvedType " + ty));
	}

	/// /// D1: the name to write for a resolvable reference type — its bare simple
	/// /// name (`java.util.Optional` → `Optional`), which the file’s `import`/`use`
	/// /// statements resolve. Types reached through resolution rather than source
	/// /// syntax go through describeViaId, which prints the full `java` crate path for
	/// /// JDK types. Type arguments are added by the caller.
	pub fn type_name(&self, r#ref: &javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType) -> java::lang::String {
		let qualified: String = r#ref.get_qualified_name();
		return qualified.substring(qualified.lastIndexOf('.') + 1);
	}

	/// /// D-T12-2: true when the target type of an anonymous class is an
	/// /// interface with exactly one abstract (non-static) method — the
	/// /// expression prints as a Rust closure.
	pub fn is_sam(&self, r#type: &javaparser_core::com::github::javaparser::ast::r#type::r#type::Type) -> bool {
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
	pub fn needs_ref(&self, ty: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		return ty.is_reference_type();
	}

	pub fn describe(&self, ty: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> java::lang::String {
		return self.describe_via_id(&ty.get_id(), &ty.get_name());
	}

	fn describe_via_id(&self, id: &java::lang::String, insert: &java::lang::String) -> java::lang::String {
		return self.describe_via_id(id, || insert);
	}

	fn describe_via_id(&self, id: &java::lang::String, insert: &java::util::function::Supplier) -> java::lang::String {
		if java::lang::instance_of::<String>(self.registry.name_of(id)) {
			return name;
		}
		if self.is_jdk(id) {
			// java::util::Map::Entry).
			return id.replace(".", "::");
		}
		self.diagnostics.error(&"Unknown identifier (not related to type solving) '%s'".formatted(id));
		// information and made the slot read as a broken comment pair.
		return "/* Java */ %s".formatted(&id.replace(".", "::"));
	}

	/// /// D-JDK: whether a binary name belongs to the JDK (the assumed `java` crate) rather than
	/// /// to the sources being transpiled.
	pub fn is_jdk(&self, id: &java::lang::String) -> bool {
		return id.startsWith("java.") || id.startsWith("javax.");
	}
}