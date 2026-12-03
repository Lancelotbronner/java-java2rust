use javaparser_core::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration;
use javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration;
use java::util::List;

/// /// An annotation member (`String value()` in `@interface X { String value(); }`), printed as a
/// /// trait method. javaparser keeps annotation members in their own {@link AnnotationMemberDeclaration}:
/// /// it is not a {@link MethodDeclaration}, so {@link JavaPreanalyzer#visit(MethodDeclaration, Object)} never
/// /// builds a {@link MethodInfo} for one and an annotation's trait body had nothing to print. The
/// /// member is abstract, never generic and takes no parameters, so {@link render} only reads the
/// /// return type — from the member's own type node, which is inside the parsed unit and therefore
/// /// still resolves (the same reason {@link ComponentFieldInfo} reads a record component's type there).
pub trait AnnotationMemberInfo: crate::java2rust::function_info::FunctionInfo {
	fn to_string(&self) -> java::lang::String;
}

pub struct AnnotationMemberInfo {
	base: crate::java2rust::function_info::FunctionInfo,
	java: javaparser_core::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration,
}

impl crate::java2rust::function_info::FunctionInfo for AnnotationMemberInfo {
	fn analyze(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		self.prepare(transpiler);
		self.base.calls.analyze(transpiler);
		// Assign all thrown errors
		for callee in self.base.calls.callees {
			self.base.thrown.addAll(&callee.thrown());
		}
		self.thrown(transpiler);
		self.render(transpiler);
	}
	/// /// Analyzes the type and value parameters (no-op when absent).
	fn prepare(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {}
	fn thrown(&self) -> java::util::Set { self.base.thrown }
	fn thrown(&self) -> java::util::Set { self.base.thrown }
	fn render(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		let r0 = 'try0: {
			self.base.return_type = if self.java.get_type().is_void_type() { "" } else { " -> %s".formatted(&transpiler.typeMapper.describe(&self.java.get_type())) };
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<RuntimeException>(e) || java::lang::instance_of::<StackOverflowError>(e) => {
				self.base.return_type = "";
				transpiler.diagnostics.error(&"Cannot analyze this annotation member: %s".formatted(&Diagnostics::reason(e)), self.java);
			},
			Err(_) => (),
			Ok(_) => (),
		}
		// default a method can carry, so the signature is printed without it and the drop is reported.
		if self.java.get_default_value().isPresent() {
			transpiler.diagnostics.error("An annotation member's default value: Rust traits have no default, so it is dropped", self.java);
		}
	}
	/// /// Whether this member is static, which decides how an unqualified call inside
	/// /// it finds its receiver (a static member through its declaring type, an instance one
	/// /// through `self`). Constructors are never static; methods and initializer blocks ask
	/// /// their declaration.
	fn is_static(&self) -> bool { false }
	fn item(&self) -> crate::java2rust::rust_item::RustItem { self.base.item }
	fn params(&self) -> crate::java2rust::rust_params::RustParams { self.base.params }
	fn calls(&self) -> crate::java2rust::rust_calls::RustCalls { self.base.calls }
}

impl crate::java2rust::annotation_member_info::AnnotationMemberInfo for AnnotationMemberInfo {
	fn to_string(&self) -> java::lang::String { "fn " + self.base.name + self.base.typarams + self.base.params + self.base.return_type + ";" }
}

impl AnnotationMemberInfo {
	pub fn new(item: &crate::java2rust::rust_item::RustItem, java: &javaparser_core::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration) -> crate::java2rust::annotation_member_info::AnnotationMemberInfo {
		let mut self_ = AnnotationMemberInfo {
			base: FunctionInfo::new(item, &crate::java2rust::annotation_member_info::AnnotationMemberInfo::id(java), &Java2Rust::escape_keyword(&Java2Rust::camel_case_to_snake_case(&java.get_name_as_string())), crate::java2rust::rust_visibility::INFERRED, // static annotation member.
	RustParams::new(crate::java2rust::rust_self::REF, &List::of())),
			java: null,
		};

		self_.java = java;
		self_
	}

	/// /// The qualified-signature shape a resolved zero-argument method has
	/// /// (`<declaring type>.<name>()`), so the id follows the same convention
	/// /// {@link MethodInfo}'s id gets from the solver.
	fn id(java: &javaparser_core::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration) -> java::lang::String {
		let ty: TypeDeclaration<?> = (java.get_parent_node().get() as TypeDeclaration<?>).as_type_declaration();
		return "%s.%s()".formatted(&ty.get_fully_qualified_name().orElse(&ty.get_name_as_string()), &java.get_name_as_string());
	}
}