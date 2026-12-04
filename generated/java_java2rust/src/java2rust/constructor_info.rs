use javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration;
use javaparser_core::com::github::javaparser::ast::body::record_declaration::RecordDeclaration;
use javaparser_core::com::github::javaparser::ast::stmt::block_stmt::BlockStmt;
use javaparser_core::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt;
use javaparser_core::com::github::javaparser::ast::stmt::statement::Statement;
use javaparser_core::com::github::javaparser::ast::r#type::reference_type::ReferenceType;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::util::stream::Collectors;

/// /// Info for a `ConstructorDeclaration`, stored on the node (see {@link RustData}).
pub trait ConstructorInfo: crate::java2rust::function_info::FunctionInfo {
	fn to_string(&self) -> java::lang::String;
	/// /// Whether this constructor builds a struct the model renders field by field: a class
	/// /// or a record (its components are the fields). An interface prints no constructor; an
	/// /// anonymous class ({@link RustItem.anon}) and an enum keep the body as it prints - the
	/// /// anon struct has no analyzed fields and {@link RustRender.renderEnum} does not print
	/// /// an enum's constructors at all.
	fn modeled(&self) -> bool;
	/// /// The value bound to {@link RECEIVER}: the sibling constructor a `this(…)` call
	/// /// delegates to, or this item's struct literal - one entry per field from
	/// /// {@link FieldInfo.defaultValue}, with the {@link BaseFieldInfo} entry taken from a
	/// /// `super(…)` call instead of the implicit no-argument one Java supplies.
	fn binding(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> java::lang::String;
	/// /// The body with the value spliced in. A body that refers to {@link RECEIVER} binds it
	/// /// before its statements and yields it at the end; otherwise the value itself is the
	/// /// body's final expression, after any statements that do not use the instance.
	fn assemble(&self, block: &java::lang::String, binding: &java::lang::String) -> java::lang::String;
	/// /// The delegation call that starts this constructor's body, if any - Java allows only
	/// /// one of the two forms, and only as the first statement.
	fn delegated(&self) -> javaparser_core::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt;
	/// /// The struct literal of this item. Fields with Java initializers use the struct's field
	/// /// defaults; the remaining fields get Java's default value. `call` replaces the `base`
	/// /// entry with the superclass constructor Java would have called with these arguments.
	/// /// A unit struct (no fields) is its own value.
	fn literal(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler, call: &java::lang::String) -> java::lang::String;
	/// /// Whether this class composes its superclass at all - only then does a `super(…)`
	/// /// call have a field to land in.
	fn composes_base(&self) -> bool;
}

pub struct ConstructorInfo {
	base: crate::java2rust::function_info::FunctionInfo,
	java: javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration,
	resolved: javaparser_core::com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration,
	consumed: javaparser_core::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt,
}

impl crate::java2rust::function_info::FunctionInfo for ConstructorInfo {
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
	fn prepare(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		self.base.typarams.analyze(self.resolved, transpiler);
		self.base.params.analyze(transpiler);
	}
	fn thrown(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		for ty in self.java.get_thrown_exceptions() {
			self.base.thrown.add(&ty.resolve());
		}
	}
	fn thrown(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		for ty in self.java.get_thrown_exceptions() {
			self.base.thrown.add(&ty.resolve());
		}
	}
	fn render(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		let success_type: String = transpiler.typeMapper.describe(&self.resolved.declaring_type());
		self.base.return_type = " -> %s ".formatted(success_type);
		// The literal comes first: describing the delegation call it may fold in needs this
		// constructor as the visitor's member, which is how {@link consumed} gets recorded
		// before the body prints.
		/* final */ let binding: String = if self.modeled() { self.binding(transpiler) } else { null };
		self.base.body = transpiler.describe(&self.java.get_body(), self);
		if binding != null {
			self.base.body = self.assemble(self.base.body, binding);
		}
		if !self.base.thrown.isEmpty() {
			let error_type: String = self.base.thrown.stream().map(ResolvedType::describe).sorted().collect(&Collectors::joining(" | "));
			self.base.return_type = " /* thrown(%s) */%s".formatted(error_type, self.base.return_type);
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

impl crate::java2rust::constructor_info::ConstructorInfo for ConstructorInfo {
	fn to_string(&self) -> java::lang::String { self.base.visibility + "fn " + self.base.name + self.base.typarams + self.base.params + self.base.return_type + self.base.body }
	/// /// Whether this constructor builds a struct the model renders field by field: a class
	/// /// or a record (its components are the fields). An interface prints no constructor; an
	/// /// anonymous class ({@link RustItem.anon}) and an enum keep the body as it prints - the
	/// /// anon struct has no analyzed fields and {@link RustRender.renderEnum} does not print
	/// /// an enum's constructors at all.
	fn modeled(&self) -> bool {
		if self.base.item == null || self.base.item.anon != null {
			return false;
		}
		if java::lang::instance_of::<RecordDeclaration>(self.base.item.java) {
			return true;
		}
		return java::lang::instance_of::<ClassOrInterfaceDeclaration>(self.base.item.java) && !d.is_interface();
	}
	/// /// The value bound to {@link RECEIVER}: the sibling constructor a `this(…)` call
	/// /// delegates to, or this item's struct literal - one entry per field from
	/// /// {@link FieldInfo.defaultValue}, with the {@link BaseFieldInfo} entry taken from a
	/// /// `super(…)` call instead of the implicit no-argument one Java supplies.
	fn binding(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> java::lang::String {
		/* final */ let inv: ExplicitConstructorInvocationStmt = self.delegated();
		if inv == null {
			return self.literal(transpiler, null);
		}
		// Described while {@link consumed} is still unset, so {@link RustVisitor} prints it
		// as the plain `<class>::new(<args>)` call every other construction is.
		/* final */ let printed: String = transpiler.describe(inv, self).trim();
		/* final */ let call: String = if printed.endsWith(";") { printed.substring(0, printed.length() - 1) } else { printed };
		if !(call.contains("::new") && (inv.is_this() || self.composes_base())) {
			// with no composed half builds no field - the statement stays in the body.
			return self.literal(transpiler, null);
		}
		self.consumed = inv;
		if inv.is_this() {
			// The sibling constructor already filled in every field, this half included.
			return call;
		}
		return self.literal(transpiler, call);
	}
	/// /// The body with the value spliced in. A body that refers to {@link RECEIVER} binds it
	/// /// before its statements and yields it at the end; otherwise the value itself is the
	/// /// body's final expression, after any statements that do not use the instance.
	fn assemble(&self, block: &java::lang::String, binding: &java::lang::String) -> java::lang::String {
		/* final */ let open: i32 = block.indexOf("{");
		/* final */ let close: i32 = block.lastIndexOf("}");
		if open < 0 || close <= open {
			// No block to splice into: an unhandled construct printed in place of the body.
			return block;
		}
		// The statements keep their own indentation; only the whitespace the block left
		// before its `}` goes, so the yielded value lands on the line after the last statement.
		/* final */ let inner: String = block.substring(open + 1, close).replaceAll("[ \\t\\r\\n]+$", "");
		if !inner.contains(crate::java2rust::constructor_info::ConstructorInfo::RECEIVER) {
			/* final */ let body: String = if inner.isEmpty() || inner.startsWith("\n") || inner.startsWith("\r") { inner } else { "\n" + inner };
			return block.substring(0, open + 1) + (if body.isEmpty() { "\n\t" } else { body + "\n\t" }) + binding + "\n}";
		}
		return block.substring(0, open + 1) + "\n\tlet mut " + crate::java2rust::constructor_info::ConstructorInfo::RECEIVER + " = " + binding + ";" + (if inner.isEmpty() { "" } else { "\n" + inner }) + "\n\t" + crate::java2rust::constructor_info::ConstructorInfo::RECEIVER + "\n}";
	}
	/// /// The delegation call that starts this constructor's body, if any - Java allows only
	/// /// one of the two forms, and only as the first statement.
	fn delegated(&self) -> javaparser_core::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt {
		/* final */ let block: BlockStmt = self.java.get_body();
		if block == null || block.get_statements().is_empty() {
			unimplemented!();
		}
		/* final */ let first: Statement = block.get_statements().get(0);
		return if java::lang::instance_of::<ExplicitConstructorInvocationStmt>(first) { inv } else { null };
	}
	/// /// The struct literal of this item. Fields with Java initializers use the struct's field
	/// /// defaults; the remaining fields get Java's default value. `call` replaces the `base`
	/// /// entry with the superclass constructor Java would have called with these arguments.
	/// /// A unit struct (no fields) is its own value.
	fn literal(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler, call: &java::lang::String) -> java::lang::String {
		if self.base.item.fields.isEmpty() {
			return self.base.item.name;
		}
		/* final */ let sb: StringBuilder = StringBuilder::new();
		sb.append(self.base.item.name).append(" {\n");
		/* final */ let has_defaults: bool = self.base.item.fields.stream().anyMatch(FieldInfo::hasDefault);
		for field in self.base.item.fields {
			if field.has_default() {
				continue;
			}
			/* final */ let value: String = if call != null && java::lang::instance_of::<BaseFieldInfo>(field) { call } else { field.default_value(transpiler) };
			sb.append("\t\t").append(field.name).append(": ").append(value).append(",\n");
		}
		if has_defaults {
			sb.append("\t\t..\n");
		}
		sb.append("\t}");
		return sb.toString();
	}
	/// /// Whether this class composes its superclass at all - only then does a `super(…)`
	/// /// call have a field to land in.
	fn composes_base(&self) -> bool { self.base.item.fields.stream().anyMatch(|field| java::lang::instance_of::<BaseFieldInfo>(field)) }
}

impl ConstructorInfo {
	pub const RECEIVER: java::lang::String = "self_";

	pub fn new(item: &crate::java2rust::rust_item::RustItem, java: &javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration, resolved: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration) -> crate::java2rust::constructor_info::ConstructorInfo {
		let mut self_ = ConstructorInfo {
			base: FunctionInfo::new(item, &(if resolved == null { java.resolve() } else { resolved }).get_qualified_signature(), "new", &RustVisibility::r#pub(&java.is_public()), RustParams::new(null, &java.get_parameters())),
			java: null,
			resolved: null,
			consumed: null,
		};

		self_.java = java;
		self_.resolved = if resolved == null { java.resolve() } else { resolved };
		self_
	}
}