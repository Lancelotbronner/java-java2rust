use javaparser_core::com::github::javaparser::ast::type::Type;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedInterfaceDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedWildcard;
use commons_lang3::org::jspecify::annotations::NonNull;
use commons_lang3::org::jspecify::annotations::Nullable;
use java::util::List;
use java::util::Map;
use java::util::function::Supplier;

/// /// Maps Java types to their printed Rust names: the primitive table, the
/// /// built-in JDK alias table, and lookup through the {@link NameRegistry}.
pub struct TypeMapper {
	registry: java2rust::name_registry::NameRegistry,
	diagnostics: java2rust::diagnostics::Diagnostics,
}

impl TypeMapper {
	static JDK_TYPES: HashMap<String, String> = Map::ofEntries(&Map::entry("java.lang.String", "String"), &Map::entry("java.lang.Integer", "i32"), &Map::entry("java.lang.Long", "i64"), &Map::entry("java.lang.Double", "f64"), &Map::entry("java.lang.Float", "f32"), &Map::entry("java.lang.Boolean", "bool"), &Map::entry("java.lang.Byte", "i8"), &Map::entry("java.lang.Short", "i16"), &Map::entry("java.lang.Character", "u16"), &Map::entry("java.lang.Object", "()"), &Map::entry("java.util.List", "Vec"), &Map::entry("java.util.Map", "HashMap"), &Map::entry("java.util.Set", "HashSet"));

	pub fn new(registry: &java2rust::name_registry::NameRegistry, diagnostics: &java2rust::diagnostics::Diagnostics) -> java2rust::type_mapper::TypeMapper {
		self.registry = registry;
		self.diagnostics = diagnostics;
	}

	pub fn describe(&self, type_: &com::github::javaparser::ast::type::type::Type) -> String {
		if type_.is_void_type() {
			return "()";
		}
		let r0 = 'try0: {
			let ty: ResolvedType = type_.resolve();
			if ty != null {
				return match self.describe(ty) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ Throwable) => {
				self.diagnostics.error_every_time(&"Couldn't describe type: %s".formatted(&e.getLocalizedMessage()));
				return "/* %s */ %s".formatted(&e.getMessage(), type_);
			},
			Err(_) => {
				return "/* %s */ %s".formatted(&e.getMessage(), type_);
			},
			Ok(_) => (),
		}
		return "/* Java */ %s".formatted(type_);
	}

	pub fn describe(&self, ty: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> String {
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
			return "&[%s]".formatted(&self.describe(&ty.as_array_type()?.get_component_type())?);
		}
		if ty.is_reference_type() {
			let ref_: ResolvedReferenceType = ty.as_reference_type()?;
			let id: String = ref_.get_id();
			if self.registry.name_of(id) instanceof String {
				return name;
			}
			// (java.util.List<String> → Vec<String>).
			if self.JDK_TYPES.get(id) instanceof String {
				return self.with_type_args(mapped, ref_);
			}
			return self.describe_via_id(id, &ref_.describe());
		}
		if ty.is_type_variable() {
			return ty.as_type_variable()?.describe();
		}
		return Err(UnsupportedOperationException::new(format!("Unknown ResolvedType {ty}")));
	}

	/// /// D1: the Rust name for a resolvable reference type — its JDK alias
	/// /// (`java.util.List` → `Vec`, `java.lang.Integer` → `i32`, …) or its
	/// /// bare simple name (`java.util.Optional` → `Optional`). Type arguments
	/// /// are added by the caller.
	pub fn type_name(&self, ref_: &com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType) -> String {
		if self.JDK_TYPES.get(&ref_.get_id()) instanceof String {
			return mapped;
		}
		let qualified: String = ref_.get_qualified_name();
		return qualified.substring(qualified.lastIndexOf('.') + 1);
	}

	/// /// D-T12-2: true when the target type of an anonymous class is an
	/// /// interface with exactly one abstract (non-static) method — the
	/// /// expression prints as a Rust closure.
	pub fn is_sam(&self, type_: &com::github::javaparser::ast::type::type::Type) -> bool {
		if type_ == null {
			return false;
		}
		let r0 = 'try0: {
			let ty: ResolvedType = type_.resolve();
			if ty.is_reference_type() {
				let decl: ResolvedReferenceTypeDeclaration = match ty.as_reference_type() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				}.get_type_declaration().orElse(null);
				if decl instanceof ResolvedInterfaceDeclaration {
					// Abstract = declared, not static, not default.
					let abstracts: i64 = iface.get_declared_methods().stream().filter(|m| !m.is_static() && !m.is_default_method()).count();
					return abstracts == 1;
				}
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ Throwable) => {
				self.diagnostics.error_every_time(&"In isSam: %s".formatted(&t.getLocalizedMessage()));
			},
			Err(_) => (),
			Ok(_) => (),
		}
		return false;
	}

	/// /// Returns true if a reference type should be printed with a leading `&`
	/// /// in a method parameter. JDK-mapped types (String, i32, Vec, …) are
	/// /// passed by value, so they do not need a reference; custom class
	/// /// reference types do.
	pub fn needs_ref(&self, ty: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		if !ty.is_reference_type() {
			return false;
		}
		let id: String = ty.as_reference_type()?.get_id();
		return !self.JDK_TYPES.containsKey(id);
	}

	fn with_type_args(&self, name: String, ref_: &com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType) -> String {
		let args: Vec<ResolvedType> = ref_.type_parameters_values();
		if args.isEmpty() {
			return name;
		}
		let sb: StringBuilder = StringBuilder::new(name).append('<');
		for i in 0..args.size() {
			if i > 0 {
				sb.append(", ");
			}
			sb.append(&self.describe_type_arg(&args.get(i)));
		}
		return sb.append('>').toString();
	}

	fn describe_type_arg(&self, arg: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> String {
		if arg.is_wildcard() {
			// D1: wildcards drop to their bound (`? extends T`, `? super T` → `T`)
			let w: ResolvedWildcard = arg.as_wildcard()?;
			if w.is_bounded() {
				return self.describe(&w.get_bounded_type()?)?;
			}
			return "?";
		}
		let r0 = 'try0: {
			return match self.describe(arg) {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ Throwable) => {
				return "/* Java */";
			},
			Err(_) => {
				return "/* Java */";
			},
			Ok(_) => {
				return match self.describe(arg) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
			}
		}
	}

	pub fn describe(&self, ty: &com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> String {
		return self.describe_via_id(&ty.get_id(), &ty.get_name());
	}

	fn describe_via_id(&self, id: String, insert: String) -> String {
		return self.describe_via_id(id, || insert);
	}

	fn describe_via_id(&self, id: String, insert: &/* Java */ java::util::function::Supplier /**/) -> String {
		if self.registry.name_of(id) instanceof String {
			return name;
		}
		if self.JDK_TYPES.get(id) instanceof String {
			return mapped;
		}
		self.diagnostics.error(&"Unknown identifier (not related to type solving) '%s'".formatted(id));
		//		return names.put(id, name);
		return "/* Java */ %s /**/".formatted(&id.replace(".", "::"));
	}
}