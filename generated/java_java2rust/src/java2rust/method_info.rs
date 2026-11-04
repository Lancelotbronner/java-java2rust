use javaparser_core::com::github::javaparser::ast::body::MethodDeclaration;
use javaparser_core::com::github::javaparser::ast::comments::Comment;
use javaparser_core::com::github::javaparser::ast::expr::AnnotationExpr;
use javaparser_core::com::github::javaparser::ast::expr::Expression;
use javaparser_core::com::github::javaparser::ast::stmt::BlockStmt;
use javaparser_core::com::github::javaparser::ast::stmt::ExpressionStmt;
use javaparser_core::com::github::javaparser::ast::stmt::ReturnStmt;
use javaparser_core::com::github::javaparser::ast::stmt::Statement;
use javaparser_core::com::github::javaparser::ast::stmt::YieldStmt;
use javaparser_core::com::github::javaparser::ast::type::ReferenceType;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedMethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
use java::util::ArrayList;
use java::util::List;
use java::util::stream::Collectors;

/// /// Info for a `MethodDeclaration`, stored on the node (see {@link RustData}).
pub trait MethodInfo: crate::java2rust::function_info::FunctionInfo {
	/// /// For one-statement bodies, the statement's expression rendered bare
	/// /// (no `return` keyword, no `;`) — used by impl-for entries.
	fn inline_body(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> java::lang::String;
	fn comment_prefix(&self) -> java::lang::String;
	fn attributes_prefix(&self) -> java::lang::String;
	fn has_body(&self) -> bool;
	fn to_string(&self) -> java::lang::String;
	/// /// Renders this method as a trait method declaration (no `pub` visibility).
	fn to_trait_method(&self) -> java::lang::String;
	/// /// Renders this method as a class-trait entry: the body is dropped even
	/// /// when present (implementations live in the impl-for blocks).
	fn to_class_trait_method(&self) -> java::lang::String;
	/// /// Renders this method as an impl-block entry: no `pub` visibility,
	/// /// one-statement bodies inline, abstract methods get an empty body.
	fn to_impl_method(&self) -> java::lang::String;
}

pub struct MethodInfo {
	item: crate::java2rust::rust_item::RustItem,
	id: java::lang::String,
	name: java::lang::String,
	visibility: /* Java */ java2rust::RustVisibility /**/,
	typarams: crate::java2rust::rust_ty_params::RustTyParams,
	params: crate::java2rust::rust_params::RustParams,
	thrown: java::util::Set,
	calls: crate::java2rust::rust_calls::RustCalls,
	return_type: java::lang::String,
	body: java::lang::String,
	java: javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration,
	resolved: javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration,
	orphans: java::util::List,
	attributes: java::util::List,
	is_gen: bool,
	inline: java::lang::String,
}

impl crate::java2rust::function_info::FunctionInfo for MethodInfo {
	fn analyze(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		self.prepare(transpiler);
		self.calls.analyze(transpiler);
		// Assign all thrown errors
		for callee in self.calls.callees {
			self.thrown.addAll(&callee.thrown());
		}
		self.thrown(transpiler);
		self.render(transpiler);
	}
	fn prepare(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		typarams.analyze(self.resolved, transpiler);
		params.analyze(transpiler);
	}
	fn thrown(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		for ty in self.java.get_thrown_exceptions() {
			thrown.add(&ty.resolve());
		}
	}
	fn render(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		let success_type: String = transpiler.typeMapper.describe(&self.java.get_type());
		return_type = if self.java.get_type().is_void_type() { "" } else { " -> %s".formatted(success_type) };
		if self.java.get_body().isPresent() {
			body = " " + transpiler.describe(&self.java.get_body().orElse(null), self);
			self.inline = self.inline_body(transpiler);
		}
		// divergent match arms in RustVisitor.visit(TryStmt)); void fns keep it.
		if !thrown.isEmpty() && self.java.get_type().is_void_type() {
			let error_type: String = thrown.stream().map(ResolvedType::describe).sorted().collect(&Collectors::joining(" | "));
			return_type = " /* thrown(%s) */%s".formatted(error_type, return_type);
		}
	}
	fn item(&self) -> crate::java2rust::rust_item::RustItem { self.item }
	fn params(&self) -> crate::java2rust::rust_params::RustParams { self.params }
	fn calls(&self) -> crate::java2rust::rust_calls::RustCalls { self.calls }
	fn thrown(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		for ty in self.java.get_thrown_exceptions() {
			thrown.add(&ty.resolve());
		}
	}
}

impl crate::java2rust::method_info::MethodInfo for MethodInfo {
	/// /// For one-statement bodies, the statement's expression rendered bare
	/// /// (no `return` keyword, no `;`) — used by impl-for entries.
	fn inline_body(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> java::lang::String {
		let b: BlockStmt = self.java.get_body().get();
		if b.get_statements().size() != 1 {
			unimplemented!();
		}
		let s: Statement = b.get_statements().get(0);
		let expr: Expression = if s instanceof ReturnStmt { r.get_expression().orElse(null) } else { if s instanceof ExpressionStmt { e.get_expression() } else { null } };
		if expr == null {
			unimplemented!();
		}
		let r0 = 'try0: {
			let v: RustVisitor = RustVisitor::new(transpiler);
			v.method = self;
			v.item = item;
			expr.accept(v, null);
			return v.to_string();
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ Throwable) => {
				transpiler.diagnostics.error_every_time(&"In inlineBody: %s".formatted(&t.getLocalizedMessage()));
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
	fn to_string(&self) -> java::lang::String { self.comment_prefix() + self.attributes_prefix() + visibility + (if self.is_gen { "gen fn " } else { "fn " }) + name + typarams + params + return_type + (if self.has_body() { body } else { " {}" }) }
	/// /// Renders this method as a trait method declaration (no `pub` visibility).
	fn to_trait_method(&self) -> java::lang::String { self.comment_prefix() + "fn " + name + typarams + params + return_type + (if self.has_body() { body } else { ";" }) }
	/// /// Renders this method as a class-trait entry: the body is dropped even
	/// /// when present (implementations live in the impl-for blocks).
	fn to_class_trait_method(&self) -> java::lang::String { self.comment_prefix() + "fn " + name + typarams + params + return_type + ";" }
	/// /// Renders this method as an impl-block entry: no `pub` visibility,
	/// /// one-statement bodies inline, abstract methods get an empty body.
	fn to_impl_method(&self) -> java::lang::String {
		let b: String = if self.inline != null { " { " + self.inline + " }" } else { (if self.has_body() { body } else { " {}" }) };
		return self.comment_prefix() + "fn " + name + typarams + params + return_type + b;
	}
}

impl MethodInfo {
	pub fn new(item: &crate::java2rust::rust_item::RustItem, java: &javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration, resolved: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration) /* thrown(java.lang.IllegalArgumentException) */ -> crate::java2rust::method_info::MethodInfo {
		super(item, &(if resolved == null { java.resolve() } else { resolved }).get_qualified_signature(), &Java2Rust::escape_keyword(&Java2Rust::camel_case_to_snake_case(&java.get_name_as_string())), &RustVisibility::r#pub(&java.is_public()), // D9: static methods are associated functions — no `&self`.
		RustParams::new(if java.is_static() { null } else { RustSelf::crate::java2rust::rust_self::RustSelf::REF }, &java.get_parameters()));
		self.java = java;
		self.resolved = if resolved == null { java.resolve() } else { resolved };
		for a in java.get_annotations() {
			let attr: String = crate::java2rust::method_info::MethodInfo::to_rust_attribute(a);
			if attr != null {
				self.attributes.add(attr);
			}
		}
		// and `mutateSelf()` is a no-op when `self` is null.
		if self.attributes.contains("#[test]") {
			params.self = null;
		}
		self.is_gen = java.get_body().isPresent() && !java.get_body().get().find_all(YieldStmt.class)?.isEmpty();
	}

	/// /// Maps a Java annotation to its Rust attribute; null if it has no Rust counterpart.
	fn to_rust_attribute(a: &javaparser_core::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr) -> java::lang::String {
		match a.get_name().get_identifier() {
			"Test" => "#[test]",
			_ => null,
		}
	}
}