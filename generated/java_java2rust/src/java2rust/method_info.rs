use javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
use javaparser_core::com::github::javaparser::ast::comments::comment::Comment;
use javaparser_core::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr;
use javaparser_core::com::github::javaparser::ast::expr::expression::Expression;
use javaparser_core::com::github::javaparser::ast::stmt;
use javaparser_core::com::github::javaparser::ast::r#type::reference_type::ReferenceType;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::util::ArrayList;
use java::util::List;
use java::util::stream::Collectors;

/// /// Info for a `MethodDeclaration`, stored on the node (see {@link RustData}).
pub trait MethodInfo: crate::java2rust::function_info::FunctionInfo {
	/// /// For one-statement bodies, the statement's expression rendered bare
	/// /// (no `return` keyword, no `;`) — used by impl-for entries. `target` prints
	/// /// the body for another struct, whose `self` reaches inherited fields through
	/// /// `base`; null keeps the declaring class.
	fn inline_body(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler, target: &crate::java2rust::rust_item::RustItem) -> java::lang::String;
	fn to_string(&self) -> java::lang::String;
	fn comment_prefix(&self) -> java::lang::String;
	fn attributes_prefix(&self) -> java::lang::String;
	fn has_body(&self) -> bool;
	/// /// Renders this method as a trait method declaration (no `pub` visibility).
	fn to_trait_method(&self) -> java::lang::String;
	/// /// Renders this method as a class-trait entry: the body is dropped even
	/// /// when present (implementations live in the impl-for blocks).
	fn to_class_trait_method(&self) -> java::lang::String;
	/// /// Renders this method as the impl-block entry of another struct: the body is
	/// /// re-rendered with that struct as the owner of `self`, which is what routes an
	/// /// inherited field through the struct’s `base` chain.
	fn to_impl_method(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler, target: &crate::java2rust::rust_item::RustItem) -> java::lang::String;
	/// /// Renders this method as an impl-block entry: no `pub` visibility,
	/// /// one-statement bodies inline, abstract methods get an empty body.
	fn to_impl_method(&self) -> java::lang::String;
	/// /// The method’s body block rendered with `target` as the owner of `self`.
	fn body_for(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler, target: &crate::java2rust::rust_item::RustItem) -> java::lang::String;
}

pub struct MethodInfo {
	base: crate::java2rust::function_info::FunctionInfo,
	java: javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration,
	resolved: javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration,
	orphans: java::util::List = ArrayList::new(),
	attributes: java::util::List = ArrayList::new(),
	is_gen: bool,
	inline: java::lang::String,
}

impl crate::java2rust::function_info::FunctionInfo for MethodInfo {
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
		let success_type: String = transpiler.typeMapper.describe(&self.java.get_type());
		self.base.return_type = if self.java.get_type().is_void_type() { "" } else { " -> %s".formatted(success_type) };
		if self.java.get_body().isPresent() {
			self.base.body = " " + transpiler.describe(&self.java.get_body().orElse(null), self);
			self.inline = self.inline_body(transpiler, null);
		}
		// divergent match arms in RustVisitor.visit(TryStmt)); void fns keep it.
		if !self.base.thrown.isEmpty() && self.java.get_type().is_void_type() {
			let error_type: String = self.base.thrown.stream().map(ResolvedType::describe).sorted().collect(&Collectors::joining(" | "));
			self.base.return_type = " /* thrown(%s) */%s".formatted(error_type, self.base.return_type);
		}
	}
	fn is_static(&self) -> bool { self.java.is_static() }
	fn item(&self) -> crate::java2rust::rust_item::RustItem { self.base.item }
	fn params(&self) -> crate::java2rust::rust_params::RustParams { self.base.params }
	fn calls(&self) -> crate::java2rust::rust_calls::RustCalls { self.base.calls }
}

impl crate::java2rust::method_info::MethodInfo for MethodInfo {
	/// /// For one-statement bodies, the statement's expression rendered bare
	/// /// (no `return` keyword, no `;`) — used by impl-for entries. `target` prints
	/// /// the body for another struct, whose `self` reaches inherited fields through
	/// /// `base`; null keeps the declaring class.
	fn inline_body(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler, target: &crate::java2rust::rust_item::RustItem) -> java::lang::String {
		let b: BlockStmt = self.java.get_body().get();
		if b.get_statements().size() != 1 {
			unimplemented!();
		}
		let s: Statement = b.get_statements().get(0);
		let expr: Expression = if java::lang::instance_of::<ReturnStmt>(s) { r.get_expression().orElse(null) } else { if java::lang::instance_of::<ExpressionStmt>(s) { e.get_expression() } else { null } };
		if expr == null {
			unimplemented!();
		}
		let r0 = 'try0: {
			let v: RustVisitor = RustVisitor::new(transpiler);
			v.method = self;
			v.item = if target != null { target } else { self.base.item };
			expr.accept(v, null);
			return v.to_string();
			break 'try0 Ok(());
		};
		match r0 {
			Err(t) if java::lang::instance_of::<RuntimeException>(t) || java::lang::instance_of::<StackOverflowError>(t) => {
				transpiler.diagnostics.error(&"Cannot print this inlined body: %s".formatted(&Diagnostics::reason(t)), expr);
				unimplemented!();
			},
			Err(_) => {
				unimplemented!();
			},
			Ok(_) => {
				return v.to_string();
			}
		}
	}
	fn to_string(&self) -> java::lang::String { self.comment_prefix() + self.attributes_prefix() + self.base.visibility + (if self.is_gen { "gen fn " } else { "fn " }) + self.base.name + self.base.typarams + self.base.params + self.base.return_type + (if self.has_body() { self.base.body } else { " {}" }) }
	fn comment_prefix(&self) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		for orphan in self.orphans {
			let rendered: String = Java2Rust::render_comment(orphan);
			if !rendered.isEmpty() {
				sb.append(rendered).append('\n');
			}
		}
		let comment: String = Java2Rust::render_comment(&self.java.get_comment().orElse(null));
		if !comment.isEmpty() {
			sb.append(comment).append('\n');
		}
		return sb.toString();
	}
	fn attributes_prefix(&self) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		for attr in self.attributes {
			sb.append(attr).append('\n');
		}
		return sb.toString();
	}
	fn has_body(&self) -> bool { self.java.get_body().isPresent() }
	/// /// Renders this method as a trait method declaration (no `pub` visibility).
	fn to_trait_method(&self) -> java::lang::String { self.comment_prefix() + "fn " + self.base.name + self.base.typarams + self.base.params + self.base.return_type + (if self.has_body() { self.base.body } else { ";" }) }
	/// /// Renders this method as a class-trait entry: the body is dropped even
	/// /// when present (implementations live in the impl-for blocks).
	fn to_class_trait_method(&self) -> java::lang::String { self.comment_prefix() + "fn " + self.base.name + self.base.typarams + self.base.params + self.base.return_type + ";" }
	/// /// Renders this method as the impl-block entry of another struct: the body is
	/// /// re-rendered with that struct as the owner of `self`, which is what routes an
	/// /// inherited field through the struct’s `base` chain.
	fn to_impl_method(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler, target: &crate::java2rust::rust_item::RustItem) -> java::lang::String {
		if target == null || target == self.base.item {
			return self.to_impl_method();
		}
		let inlined: String = if self.has_body() { self.inline_body(transpiler, target) } else { null };
		let block: String = if inlined != null { null } else { self.body_for(transpiler, target) };
		let b: String = if inlined != null { " { " + inlined + " }" } else { (if block != null { block } else { " {}" }) };
		return self.comment_prefix() + "fn " + self.base.name + self.base.typarams + self.base.params + self.base.return_type + b;
	}
	/// /// Renders this method as the impl-block entry of another struct: the body is
	/// /// re-rendered with that struct as the owner of `self`, which is what routes an
	/// /// inherited field through the struct’s `base` chain.
	fn to_impl_method(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler, target: &crate::java2rust::rust_item::RustItem) -> java::lang::String {
		if target == null || target == self.base.item {
			return self.to_impl_method();
		}
		let inlined: String = if self.has_body() { self.inline_body(transpiler, target) } else { null };
		let block: String = if inlined != null { null } else { self.body_for(transpiler, target) };
		let b: String = if inlined != null { " { " + inlined + " }" } else { (if block != null { block } else { " {}" }) };
		return self.comment_prefix() + "fn " + self.base.name + self.base.typarams + self.base.params + self.base.return_type + b;
	}
	/// /// The method’s body block rendered with `target` as the owner of `self`.
	fn body_for(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler, target: &crate::java2rust::rust_item::RustItem) -> java::lang::String {
		let block: BlockStmt = self.java.get_body().orElse(null);
		if block == null {
			unimplemented!();
		}
		let v: RustVisitor = RustVisitor::new(transpiler);
		v.method = self;
		v.item = target;
		block.accept(v, null);
		return " " + v;
	}
}

impl MethodInfo {
	pub fn new(item: &crate::java2rust::rust_item::RustItem, java: &javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration, resolved: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration) /* thrown(java.lang.IllegalArgumentException) */ -> crate::java2rust::method_info::MethodInfo {
		let mut self_ = MethodInfo {
			base: FunctionInfo::new(item, &(if resolved == null { java.resolve() } else { resolved }).get_qualified_signature(), &Java2Rust::escape_keyword(&Java2Rust::camel_case_to_snake_case(&java.get_name_as_string())), &RustVisibility::r#pub(&java.is_public()), // D9: static methods are associated functions — no `&self`.
	RustParams::new(if java.is_static() { null } else { crate::java2rust::rust_self::REF }, &java.get_parameters())),
			java: null,
			resolved: null,
			is_gen: false,
			inline: null,
			..
		};

		self_.java = java;
		self_.resolved = if resolved == null { java.resolve() } else { resolved };
		for a in java.get_annotations() {
			let attr: String = crate::java2rust::method_info::MethodInfo::to_rust_attribute(a);
			if attr != null {
				self_.attributes.add(attr);
			}
		}
		// and `mutateSelf()` is a no-op when `self` is null.
		if self_.attributes.contains("#[test]") {
			self_.base.params.self = null;
		}
		self_.is_gen = java.get_body().isPresent() && !java.get_body().get().find_all(java::lang::class_of::<YieldStmt>())?.isEmpty();
		self_
	}

	/// /// Maps a Java annotation to its Rust attribute; null if it has no Rust counterpart.
	fn to_rust_attribute(a: &javaparser_core::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr) -> java::lang::String {
		match a.get_name().get_identifier() {
			"Test" => "#[test]",
			_ => null,
		}
	}
}