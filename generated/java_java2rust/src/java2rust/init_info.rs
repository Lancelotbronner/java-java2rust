use crate::java2rust::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::ast::body::body_declaration::BodyDeclaration;
use javaparser_core::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration;
use javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration;

/// /// Info for an `InitializerDeclaration` (static block), stored on the node
/// /// (see {@link RustData}).
pub trait InitInfo: FunctionInfo {
	/// /// The block's own line plus the translated body, every line commented. The reason differs by
	/// /// form: a static block's writes belong in the declaring field's `const`/`static` initializer
	/// /// (D-CONST), an instance block's in the constructor's struct literal.
	fn to_string(&self) -> String;
}

pub struct InitInfo {
	base: FunctionInfo,
	java: InitializerDeclaration,
}

impl FunctionInfo for InitInfo {
	fn analyze(&self, transpiler: &JavaTranspiler) {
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
	fn prepare(&self, transpiler: &JavaTranspiler) {}
	fn thrown(&self) -> Set { self.base.thrown }
	fn thrown(&self) -> Set { self.base.thrown }
	/// /// Renders the body through the transpiler, so a reader of {@link toString} sees the model's
	/// /// own call shapes rather than raw Java (`X.class` — `java::lang::class_of::<T>()`,
	/// /// `new X()` — `<T>::new(…)`), and reports the block itself as the construct Rust cannot
	/// /// express: there is no initializer block, so the statements could never run (a module-level
	/// /// `static` of D-CONST is not an assignable binding, and a function standing in for the block
	/// /// would have no caller).
	fn render(&mut self, transpiler: &JavaTranspiler) {
		let r0 = 'try0: {
			self.base.body = transpiler.describe(&self.java.get_body(), self);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<RuntimeException>(e) || java::lang::instance_of::<StackOverflowError>(e) => {
				self.base.body = "";
				transpiler.diagnostics.error(&"Cannot analyze this initializer: %s".formatted(&Diagnostics::reason(e)), self.java);
			},
			Err(_) => (),
			Ok(_) => (),
		}
		transpiler.diagnostics.error(&"%s initializer block: Rust has no equivalent, so its body is commented out".formatted(if self.java.is_static() { "A static" } else { "An instance" }), self.java);
	}
	fn is_static(&self) -> bool { self.java.is_static() }
	fn item(&self) -> RustItem { self.base.item }
	fn params(&self) -> RustParams { self.base.params }
	fn calls(&self) -> RustCalls { self.base.calls }
}

impl InitInfo for InitInfo {
	/// /// The block's own line plus the translated body, every line commented. The reason differs by
	/// /// form: a static block's writes belong in the declaring field's `const`/`static` initializer
	/// /// (D-CONST), an instance block's in the constructor's struct literal.
	fn to_string(&self) -> String {
		/* final */ let commented: String = RustItem::commented(&"init %s".formatted(self.base.body));
		/* final */ let reason: String = if self.java.is_static() { "Rust has no static initializer" } else { "Rust has no instance initializer, so its writes belong in the constructor" };
		/* final */ let at: i32 = commented.indexOf('\n');
		return if at < 0 { "%s  // %s".formatted(commented, reason) } else { "%s  // %s%s".formatted(&commented.substring(0, at), reason, &commented.substring(at)) };
	}
}

impl InitInfo {
	pub fn new(item: &RustItem, java: &InitializerDeclaration) -> InitInfo {
		let mut self_ = InitInfo {
			base: FunctionInfo::new(item, &InitInfo::id(java), "init", crate::java2rust::rust_visibility::INFERRED, crate::java2rust::rust_params::EMPTY),
			java: null,
		};

		self_.java = java;
		self_
	}

	fn id(java: &InitializerDeclaration) -> String {
		let ty: TypeDeclaration<?> = ((java.get_parent_node().get()) as BodyDeclaration<?>).as_type_declaration()?;
		return ty.get_fully_qualified_name().orElse(&ty.get_name_as_string());
	}
}