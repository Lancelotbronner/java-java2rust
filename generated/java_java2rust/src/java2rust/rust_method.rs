use javaparser_core::com::github::javaparser::ast::body::MethodDeclaration;
use javaparser_core::com::github::javaparser::ast::comments::Comment;
use javaparser_core::com::github::javaparser::ast::expr::AnnotationExpr;
use javaparser_core::com::github::javaparser::ast::expr::Expression;
use javaparser_core::com::github::javaparser::ast::stmt::BlockStmt;
use javaparser_core::com::github::javaparser::ast::stmt::ExpressionStmt;
use javaparser_core::com::github::javaparser::ast::stmt::ReturnStmt;
use javaparser_core::com::github::javaparser::ast::stmt::Statement;
use javaparser_core::com::github::javaparser::ast::type::ReferenceType;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedMethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
use commons_lang3::org::jspecify::annotations::NonNull;
use java::util::ArrayList;
use java::util::HashSet;
use java::util::List;
use java::util::Set;
use java::util::stream::Collectors;

pub struct RustMethod {
	java: com::github::javaparser::ast::body::method_declaration::MethodDeclaration,
	resolved: com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration,
	id: String,
	visibility: /* Java */ java2rust::RustVisibility /**/,
	name: String,
	typarams: java2rust::rust_ty_params::RustTyParams,
	params: java2rust::rust_params::RustParams,
	thrown: HashSet<com::github::javaparser::resolution::types::resolved_type::ResolvedType>,
	calls: java2rust::rust_calls::RustCalls,
	orphans: Vec<com::github::javaparser::ast::comments::comment::Comment>,
	attributes: Vec<String>,
	is_gen: bool,
	item: java2rust::rust_item::RustItem,
	return_type: String,
	body: String,
	inline: String,
}

impl RustMethod {
	pub fn new(item: &java2rust::rust_item::RustItem, java: &com::github::javaparser::ast::body::method_declaration::MethodDeclaration, resolved: &com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration) -> java2rust::rust_method::RustMethod {
		self.item = item;
		self.java = java;
		self.resolved = if resolved == null { java.resolve() } else { resolved };
		self.id = self.resolved.get_qualified_signature();
		self.visibility = RustVisibility::pub_(&java.is_public());
		self.name = Java2Rust::escape_keyword(&Java2Rust::camel_case_to_snake_case(&java.get_name_as_string()));
		// D9: static methods are associated functions — no `&self`.
		self.params = RustParams::new(if java.is_static() { null } else { RustSelf::java2rust::rust_self::RustSelf::REF }, &java.get_parameters());
		for a in java.get_annotations() {
			let attr: String = java2rust::rust_method::RustMethod::to_rust_attribute(a);
			if attr != null {
				self.attributes.add(attr);
			}
		}
		// and `mutateSelf()` is a no-op when `self` is null.
		if self.attributes.contains("#[test]") {
			self.params.self = null;
		}
		self.is_gen = java.get_body().isPresent() && !java.get_body().get().find_all(YieldStmt.class).isEmpty();
	}

	pub fn analyze(&mut self, transpiler: &java2rust::java_transpiler::JavaTranspiler, item: &java2rust::rust_item::RustItem) {
		self.typarams.analyze(self.resolved, transpiler);
		self.params.analyze(transpiler);
		self.calls.analyze(transpiler);
		// Assign all thrown errors
		for callee in self.calls.callees {
			self.thrown.addAll(&callee.thrown());
		}
		for ty in self.java.get_thrown_exceptions() {
			self.thrown.add(&ty.resolve());
		}
		// Method analysis
		let success_type: String = transpiler.describe(&self.java.get_type());
		self.return_type = if self.java.get_type().is_void_type() { "" } else { " -> %s".formatted(success_type) };
		if self.java.get_body().isPresent() {
			self.body = format!(" {a0 = transpiler.describe(&self.java.get_body().orElse(null), self)}");
			self.inline = self.inline_body(transpiler);
		}
		// divergent match arms in RustVisitor.visit(TryStmt)); void fns keep it.
		if !self.thrown.isEmpty() && self.java.get_type().is_void_type() {
			let error_type: String = self.thrown.stream().map(ResolvedType::describe).sorted().collect(&Collectors::joining(" | "));
			self.return_type = " /* thrown(%s) */%s".formatted(error_type, self.return_type);
		}
	}

	/// /// For one-statement bodies, the statement's expression rendered bare
	/// /// (no `return` keyword, no `;`) — used by impl-for entries.
	fn inline_body(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) -> String {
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
			v.item = self.item;
			expr.accept(v, null);
			return v.to_string();
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ Throwable) => {
				System::err.printf("In inlineBody: %s\n", &t.getLocalizedMessage());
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

	fn comment_prefix(&self) -> String {
		let sb: StringBuilder = StringBuilder::new();
		for orphan in self.orphans {
			let rendered: String = Java2Rust::render_comment(orphan)?;
			if !rendered.isEmpty() {
				sb.append(rendered).append('\n');
			}
		}
		let comment: String = Java2Rust::render_comment(&self.java.get_comment().orElse(null))?;
		if !comment.isEmpty() {
			sb.append(comment).append('\n');
		}
		return sb.toString();
	}

	fn attributes_prefix(&self) -> String {
		let sb: StringBuilder = StringBuilder::new();
		for attr in self.attributes {
			sb.append(attr).append('\n');
		}
		return sb.toString();
	}

	fn has_body(&self) -> bool {
		return self.java.get_body().isPresent();
	}

	/// /// Maps a Java annotation to its Rust attribute; null if it has no Rust counterpart.
	fn to_rust_attribute(a: &com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr) -> String {
		match a.get_name().get_identifier() {
			"Test" => "#[test]",
			_ => null,
		}
	}

	pub fn to_string(&self) -> String {
		return self.comment_prefix()? + self.attributes_prefix() + self.visibility + (if self.is_gen { "gen fn " } else { "fn " }) + self.name + self.typarams + self.params + self.return_type + (if self.has_body() { self.body } else { " {}" });
	}

	/// /// Renders this method as a trait method declaration (no `pub` visibility).
	pub fn to_trait_method(&self) -> String {
		return format!("{a0 = self.comment_prefix()?}fn {a1 = self.name}{a2 = self.typarams}{a3 = self.params}{a4 = self.return_type}{a5 = (if self.has_body() { self.body } else { ";" })}");
	}

	/// /// Renders this method as a class-trait entry: the body is dropped even
	/// /// when present (implementations live in the impl-for blocks).
	pub fn to_class_trait_method(&self) -> String {
		return format!("{a0 = self.comment_prefix()?}fn {a1 = self.name}{a2 = self.typarams}{a3 = self.params}{a4 = self.return_type};");
	}

	/// /// Renders this method as an impl-block entry: no `pub` visibility,
	/// /// one-statement bodies inline, abstract methods get an empty body.
	pub fn to_impl_method(&self) -> String {
		let b: String = if self.inline != null { format!(" { {a0 = self.inline} }") } else { (if self.has_body() { self.body } else { " {}" }) };
		return format!("{a0 = self.comment_prefix()?}fn {a1 = self.name}{a2 = self.typarams}{a3 = self.params}{a4 = self.return_type}{b}");
	}

	pub fn item(&self) -> java2rust::rust_item::RustItem {
		return self.item;
	}

	pub fn params(&self) -> java2rust::rust_params::RustParams {
		return self.params;
	}

	pub fn calls(&self) -> java2rust::rust_calls::RustCalls {
		return self.calls;
	}

	pub fn thrown(&self) -> HashSet<com::github::javaparser::resolution::types::resolved_type::ResolvedType> {
		return self.thrown;
	}
}

impl java2rust::i_rust_function::IRustFunction for RustMethod {}