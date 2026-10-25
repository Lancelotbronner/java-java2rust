use javaparser_core::com::github::javaparser::ast;
use javaparser_core::com::github::javaparser::ast::body;
use javaparser_core::com::github::javaparser::ast::comments;
use javaparser_core::com::github::javaparser::ast::expr;
use javaparser_core::com::github::javaparser::ast::modules;
use javaparser_core::com::github::javaparser::ast::stmt;
use javaparser_core::com::github::javaparser::ast::type;
use javaparser_core::com::github::javaparser::ast::visitor::VoidVisitorAdapter;
use javaparser_core::com::github::javaparser::resolution::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedMethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedValueDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
use javaparser_core::com::github::javaparser::symbolsolver::javaparsermodel::declarations::JavaParserEnumConstantDeclaration;
use javaparser_core::com::github::javaparser::symbolsolver::javaparsermodel::declarations::JavaParserFieldDeclaration;
use javaparser_core::com::github::javaparser::symbolsolver::javaparsermodel::declarations::JavaParserParameterDeclaration;
use javaparser_core::com::github::javaparser::quality::NotNull;
use javaparser_core::com::github::javaparser::symbolsolver::javaparsermodel::declarations::JavaParserVariableDeclaration;
use javaparser_core::com::github::javaparser::symbolsolver::reflectionmodel::ReflectionEnumConstantDeclaration;
use commons_lang3::org::apache::commons::lang3::StringUtils;
use commons_lang3::org::apache::commons::lang3::Strings;
use commons_lang3::org::jspecify::annotations::Nullable;
use java::util;
use java::util::function::Function;
use java::util::stream::Collectors;
use javaparser_core::com::github::javaparser::utils::PositionUtils::sortByBeginPosition;
use javaparser_core::com::github::javaparser::utils::Utils::isNullOrEmpty;
use java::util::Collections::reverse;

pub trait RustVisitor: com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter {
	fn to_string(&self) -> String;
	fn get_source(&self) -> String;
	fn print_javadoc(&self, javadoc: &com::github::javaparser::ast::comments::javadoc_comment::JavadocComment, arg: ());
	fn accept_and_copy(&self, n: &com::github::javaparser::ast::node::Node, arg: ()) -> String;
	// Java `+` over a chain that includes a string literal has no Rust operator;
	// it becomes a single `format!` call (D10).
	fn is_string_concatenation(&self, n: &com::github::javaparser::ast::expr::binary_expr::BinaryExpr) -> bool;
	fn print_members(&self, members: Vec<com::github::javaparser::ast::body::body_declaration::BodyDeclaration>, arg: (), filter: &/* Java */ java::util::function::Function /**/);
	fn print_type_parameters(&self, args: Vec<com::github::javaparser::ast::type::type_parameter::TypeParameter>, arg: ());
	fn print_type_args(&self, args: Vec<com::github::javaparser::ast::type::type::Type>, arg: ());
	/// /// Prints a non-type call scope (receiver) through its normal visitor
	/// /// path — simple names get snake_cased (`x_a_a`), `System.out`/`this.x`
	/// /// print unchanged. Type scopes (static calls) use printTypeScope instead.
	fn print_scope(&self, scope: &com::github::javaparser::ast::expr::expression::Expression, arg: ());
	/// /// D2: a type scope on a static call strips to the simple name
	/// /// (`java.util.List::of` → `List::of`). JavaParser parses dotted scopes
	/// /// as FieldAccessExprs, and `FieldAccessExpr.resolve()` does not solve
	/// /// package-qualified names, so the caller decides "this scope is a type"
	/// /// from the resolved call (static + explicit scope) instead.
	fn print_type_scope(&self, scope: &com::github::javaparser::ast::expr::expression::Expression, arg: ());
	/// /// The full dotted name of a NameExpr / nested-FieldAccessExpr
	/// /// expression (`java.util.List`), or null if the expression is some
	/// /// other shape.
	fn full_dotted_name(&self, e: &com::github::javaparser::ast::expr::expression::Expression) -> String;
	/// /// A ternary branch with side effects: `x++`/`x--` is an expression in Java
	/// /// (yields the old value), so it is inlined as "capture, mutate, yield the
	/// /// old value" — `let v = x; x += 1; v` — because Rust's `x += 1` is `()`.
	fn print_ternary_branch(&self, e: &com::github::javaparser::ast::expr::expression::Expression, arg: ());
	fn remove_plus_and_suffix(&self, mut value: String, search_strings: &[/* Java */ java::lang::CharSequence /**/]) -> String;
	fn is_name_expr(&self, e: &com::github::javaparser::ast::expr::expression::Expression, var_name: String) -> bool;
	fn is_increment_of(&self, e: &com::github::javaparser::ast::expr::expression::Expression, var_name: String) -> bool;
	fn is_decrement_of(&self, e: &com::github::javaparser::ast::expr::expression::Expression, var_name: String) -> bool;
	/// /// True if the local binding is mutated (assigned / ++ / --) anywhere in its
	/// /// enclosing block, so the `let` must be rendered `let mut`.
	fn is_local_mutated(&self, name_node: &com::github::javaparser::ast::expr::simple_name::SimpleName) -> bool;
	/// /// WS7: prints an enum constant as `<Enum>::<Variant>`; the enum name
	/// /// comes from the registered IR item when available.
	fn print_enum_constant(&self, resolved: &com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration) /* thrown(java.lang.UnsupportedOperationException) */;
	/// /// D-T12-2: renders a single-abstract-method anonymous class as a
	/// /// closure; the SAM method's body statements become the closure body.
	fn print_anon_closure(&self, n: &com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr, arg: ());
	/// /// Prints a tail-position switch expression as `match …` (arms indented
	/// /// one level), with a `return` prefix only when `withReturn`.
	fn print_tail_match(&mut self, se: &com::github::javaparser::ast::expr::switch_expr::SwitchExpr, arg: (), with_return: bool);
	/// /// Prints a try-with-resources declaration as `let name: Type = init`
	/// /// (name keyword-escaped; a `var` resource takes its initializer's
	/// /// resolved type).
	fn print_resource(&self, decl: &com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr, arg: ()) /* thrown(java.lang.UnsupportedOperationException) */;
	fn is_embedded_in_stmt(&self, n: &com::github::javaparser::ast::expr::unary_expr::UnaryExpr) -> bool;
	fn to_snake_if_necessary(&self, n: String) -> String;
	fn replace_throws(&self, n: &com::github::javaparser::ast::body::method_declaration::MethodDeclaration, arg: (), type_string: String);
	fn encapsulate_if_not_block(&self, n: &com::github::javaparser::ast::stmt::statement::Statement, arg: ());
	fn print_arguments(&self, args: Vec<com::github::javaparser::ast::expr::expression::Expression>, arg: ());
	fn print_body_unwrapped(&self, n: &com::github::javaparser::ast::stmt::statement::Statement, arg: ());
	fn print_orphan_comments_before_this_child_node(&self, node: &com::github::javaparser::ast::node::Node) /* thrown(java.lang.RuntimeException) */;
	fn print_orphan_comments_ending(&self, node: &com::github::javaparser::ast::node::Node);
	fn accept_and_cut(&self, n: &com::github::javaparser::ast::node::Node, arg: ()) -> String;
	fn default_value(&self, type_: String) -> String;
	fn get_array_declaration(&self, type_or_default_value: String, dims: Vec<String>) -> String;
	fn print_java_comment(&self, javacomment: &com::github::javaparser::ast::comments::comment::Comment, arg: ());
	fn replace_length_at_end(&self, field_access: String) -> String;
	fn gen_string_expr_sequence(&self, n: &com::github::javaparser::ast::expr::binary_expr::BinaryExpr) -> Vec<com::github::javaparser::ast::node::Node>;
	fn gen_string_part(&self, n: &com::github::javaparser::ast::node::Node, result: Vec<com::github::javaparser::ast::node::Node>);
	// Emits `format!("…")` for a `+` chain: string literals stay inline in the
	// format string, variable operands become named inline arguments `{ident}`
	// (complex expressions get a generated name, `{a0 = …}`) — D10.
	fn print_string_expression(&self, n: &com::github::javaparser::ast::expr::binary_expr::BinaryExpr, arg: ());
	fn is_float_in_siblings(&self, n: &com::github::javaparser::ast::node::Node) -> bool;
	/*
		@Override
		public void visit(final IntegerLiteralMinValueExpr n, final Object arg) {
			printJavaComment(n.getComment(), arg);
			printer.print(n.getValue());
		}
	
		@Override
		public void visit(final LongLiteralMinValueExpr n, final Object arg) {
			printJavaComment(n.getComment(), arg);
			printer.print(n.getValue());
		}
	
		@Override
		public void visit(MultiTypeParameter n, Object arg) {
			printModifiers(n.getModifiers());
	
			Type type = n.getType();
			if (type != null) {
				type.accept(this, arg);
			}
	
			printer.print(" ");
			n
				.getId()
				.accept(this, arg);
		}
	
		@Override
		public void visit(final TypeDeclarationStmt n, final Object arg) {
			printJavaComment(n.getComment(), arg);
			n
				.getTypeDeclaration()
				.accept(this, arg);
		}
		 */
	fn is_float_in_history(&self, n: &com::github::javaparser::ast::node::Node) -> bool;
	/*
		@Override
		public void visit(final EmptyMemberDeclaration n, final Object arg) {
			printJavaComment(n.getComment(), arg);
			printer.print(";");
		}
		 */
	fn stop_history_search(&self, n: &com::github::javaparser::ast::node::Node) -> bool;
}

pub struct RustVisitor {
	transpiler: java2rust::java_transpiler::JavaTranspiler,
	printer: java2rust::rust_printer::RustPrinter,
	try_block: /* Java */ java::util::Stack /**/,
	item: java2rust::rust_item::RustItem,
	method: java2rust::i_rust_function::IRustFunction,
	is_var_decl_stmt: bool = true,
	is_mutating: bool = false,
	last_switch_entry: bool = false,
}

impl com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter for RustVisitor {
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}
	fn visit(&self, n: &com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: ()) {
		self.printer.start_comment();
		self.printer.print("AnnotationDeclaration");
		self.printer.println(&n.to_string());
		self.printer.end_comment();
	}
}

impl java2rust::rust_visitor::RustVisitor for RustVisitor {
	fn to_string(&self) -> String { self.printer.to_string() }
	fn get_source(&self) -> String { self.printer.get_source() }
	fn print_javadoc(&self, javadoc: &com::github::javaparser::ast::comments::javadoc_comment::JavadocComment, arg: ()) {
		if javadoc != null {
			javadoc.accept(self, arg);
		}
	}
	fn accept_and_copy(&self, n: &com::github::javaparser::ast::node::Node, arg: ()) -> String {
		let mark: i32 = self.printer.push();
		n.accept(self, arg);
		let result: String = self.printer.get_mark(mark);
		self.printer.drop();
		return result;
	}
	// Java `+` over a chain that includes a string literal has no Rust operator;
	// it becomes a single `format!` call (D10).
	fn is_string_concatenation(&self, n: &com::github::javaparser::ast::expr::binary_expr::BinaryExpr) -> bool { self.gen_string_expr_sequence(n).stream().anyMatch(|node| node instanceof StringLiteralExpr) }
	fn print_members(&self, members: Vec<com::github::javaparser::ast::body::body_declaration::BodyDeclaration>, arg: (), filter: &/* Java */ java::util::function::Function /**/) {
		for /* final */ member in members {
			if filter == null || filter.apply(member) {
				member.accept(self, arg);
			}
		}
	}
	fn print_type_parameters(&self, args: Vec<com::github::javaparser::ast::type::type_parameter::TypeParameter>, arg: ()) {
		if !com::github::javaparser::utils::utils::Utils::is_null_or_empty(args) {
			self.printer.print("<");
			{
				/* final */ let mut i: Iterator<TypeParameter> = args.iterator();
				while i.hasNext() {
					/* final */ let t: TypeParameter = i.next();
					t.accept(self, arg);
					if i.hasNext() {
						self.printer.print(", ");
					}
				}
			}
			self.printer.print(">");
		}
	}
	fn print_type_args(&self, args: Vec<com::github::javaparser::ast::type::type::Type>, arg: ()) {
		if !com::github::javaparser::utils::utils::Utils::is_null_or_empty(args) {
			self.printer.print("<");
			{
				/* final */ let mut i: Iterator<Type> = args.iterator();
				while i.hasNext() {
					/* final */ let t: Type = i.next();
					t.accept(self, arg);
					if i.hasNext() {
						self.printer.print(", ");
					}
				}
			}
			self.printer.print(">");
		}
	}
	/// /// Prints a non-type call scope (receiver) through its normal visitor
	/// /// path — simple names get snake_cased (`x_a_a`), `System.out`/`this.x`
	/// /// print unchanged. Type scopes (static calls) use printTypeScope instead.
	fn print_scope(&self, scope: &com::github::javaparser::ast::expr::expression::Expression, arg: ()) {
		if scope == null {
			return;
		}
		scope.accept(self, arg);
	}
	/// /// D2: a type scope on a static call strips to the simple name
	/// /// (`java.util.List::of` → `List::of`). JavaParser parses dotted scopes
	/// /// as FieldAccessExprs, and `FieldAccessExpr.resolve()` does not solve
	/// /// package-qualified names, so the caller decides "this scope is a type"
	/// /// from the resolved call (static + explicit scope) instead.
	fn print_type_scope(&self, scope: &com::github::javaparser::ast::expr::expression::Expression, arg: ()) {
		let full: String = self.full_dotted_name(scope);
		if full != null {
			self.printer.print(&full.substring(full.lastIndexOf('.') + 1));
		}else {scope.accept(self, arg);
		}
	}
	/// /// The full dotted name of a NameExpr / nested-FieldAccessExpr
	/// /// expression (`java.util.List`), or null if the expression is some
	/// /// other shape.
	fn full_dotted_name(&self, e: &com::github::javaparser::ast::expr::expression::Expression) -> String {
		if e.is_name_expr() {
			return e.as_name_expr()?.get_name_as_string();
		}
		if e.is_field_access_expr() {
			let sc: Expression = e.as_field_access_expr()?.get_scope();
			if sc == null {
				return e.as_field_access_expr()?.get_name_as_string();
			}
			let prefix: String = self.full_dotted_name(sc)?;
			return if prefix == null { null } else { format!("{prefix}.{a0 = e.as_field_access_expr()?.get_name_as_string()}") };
		}
		unimplemented!();
	}
	/// /// A ternary branch with side effects: `x++`/`x--` is an expression in Java
	/// /// (yields the old value), so it is inlined as "capture, mutate, yield the
	/// /// old value" — `let v = x; x += 1; v` — because Rust's `x += 1` is `()`.
	fn print_ternary_branch(&self, e: &com::github::javaparser::ast::expr::expression::Expression, arg: ()) {
		if e instanceof UnaryExpr {
			/* final */ let op: Operator = ue.get_operator();
			if op == UnaryExpr::Operator::POSTFIX_INCREMENT || op == UnaryExpr::Operator::PREFIX_INCREMENT || op == UnaryExpr::Operator::POSTFIX_DECREMENT || op == UnaryExpr::Operator::PREFIX_DECREMENT {
				self.printer.print("let v = ");
				ue.get_expression().accept(self, arg);
				self.printer.print("; ");
				ue.get_expression().accept(self, arg);
				self.printer.print(if op == UnaryExpr::Operator::POSTFIX_INCREMENT || op == UnaryExpr::Operator::PREFIX_INCREMENT { " += 1; v" } else { " -= 1; v" });
				return;
			}
		}
		e.accept(self, arg);
	}
	fn remove_plus_and_suffix(&self, mut value: String, search_strings: &[/* Java */ java::lang::CharSequence /**/]) -> String {
		if value.startsWith("+") {
			value = value.substring(1);
		}
		if value.startsWith(".") {
			value = format!("0{value}");
		}
		if Strings::org::apache::commons::lang3::strings::Strings::CS.ends_with_any(value, search_strings) {
			value = value.substring(0, value.length() - 1);
		}
		if value.endsWith(".") {
			value = format!("{value}0");
		}
		value = value.replace("d.", ".");
		return value;
	}
	fn is_name_expr(&self, e: &com::github::javaparser::ast::expr::expression::Expression, var_name: String) -> bool { e instanceof NameExpr && ne.get_name_as_string().equals(var_name) }
	fn is_increment_of(&self, e: &com::github::javaparser::ast::expr::expression::Expression, var_name: String) -> bool { e instanceof UnaryExpr && (ue.get_operator() == UnaryExpr::Operator::POSTFIX_INCREMENT || ue.get_operator() == UnaryExpr::Operator::PREFIX_INCREMENT) && self.is_name_expr(&ue.get_expression(), var_name) }
	fn is_decrement_of(&self, e: &com::github::javaparser::ast::expr::expression::Expression, var_name: String) -> bool { e instanceof UnaryExpr && (ue.get_operator() == UnaryExpr::Operator::POSTFIX_DECREMENT || ue.get_operator() == UnaryExpr::Operator::PREFIX_DECREMENT) && self.is_name_expr(&ue.get_expression(), var_name) }
	/// /// True if the local binding is mutated (assigned / ++ / --) anywhere in its
	/// /// enclosing block, so the `let` must be rendered `let mut`.
	fn is_local_mutated(&self, name_node: &com::github::javaparser::ast::expr::simple_name::SimpleName) -> bool {
		let name: String = name_node.get_identifier();
		let mut scope: Node = name_node;
		while scope != null && !(scope instanceof BlockStmt) scope = scope.get_parent_node().orElse(null);
		if scope == null {
			return false;
		}
		return !scope.find_all(Node.class, |node| (node instanceof AssignExpr && self.is_name_expr(&a.get_target(), name)) || (node instanceof UnaryExpr && (u.get_operator() == UnaryExpr::Operator::PREFIX_INCREMENT || u.get_operator() == UnaryExpr::Operator::PREFIX_DECREMENT || u.get_operator() == UnaryExpr::Operator::POSTFIX_INCREMENT || u.get_operator() == UnaryExpr::Operator::POSTFIX_DECREMENT) && self.is_name_expr(&u.get_expression(), name))).isEmpty();
	}
	/// /// WS7: prints an enum constant as `<Enum>::<Variant>`; the enum name
	/// /// comes from the registered IR item when available.
	fn print_enum_constant(&self, resolved: &com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration) /* thrown(java.lang.UnsupportedOperationException) */ {
		let r0 = 'try0: {
			let id: String = match resolved.get_type().as_reference_type() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			}.get_id();
			let item: RustItem = self.transpiler.item(id);
			if item != null {
				self.printer.print(item.name);
				self.printer.print("::");
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ Throwable) => {
				System::err.printf("In printEnumConstant: %s\n", &t.getLocalizedMessage());
			},
			Err(_) => (),
			Ok(_) => (),
		}
		self.printer.print(&Java2Rust::to_pascal_case(&resolved.get_name()));
	}
	/// /// D-T12-2: renders a single-abstract-method anonymous class as a
	/// /// closure; the SAM method's body statements become the closure body.
	fn print_anon_closure(&self, n: &com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr, arg: ()) {
		let m: MethodDeclaration = n.get_anonymous_class_body().get().stream().filter(|x| x instanceof MethodDeclaration && !md.is_static() && md.get_body().isPresent()).map(|x| x as MethodDeclaration).findFirst().orElse(null);
		let params: String = if m == null { "" } else { m.get_parameters().stream().map(|p| self.to_snake_if_necessary(&p.get_name_as_string())).collect(&Collectors::joining(", ")) };
		if m == null || m.get_body().get().get_statements().is_empty() {
			self.printer.print("|");
			self.printer.print(params);
			self.printer.print("|");
			self.printer.print(" {}");
			return;
		}
		self.printer.print("|");
		self.printer.print(params);
		self.printer.println("| {");
		self.printer.indent();
		for s in m.get_body().get().get_statements() {
			s.accept(self, arg);
			self.printer.println();
		}
		self.printer.unindent();
		self.printer.print("}");
	}
	/// /// Prints a tail-position switch expression as `match …` (arms indented
	/// /// one level), with a `return` prefix only when `withReturn`.
	fn print_tail_match(&mut self, se: &com::github::javaparser::ast::expr::switch_expr::SwitchExpr, arg: (), with_return: bool) {
		if with_return {
			self.printer.print("return ");
		}
		self.printer.print("match ");
		se.get_selector().accept(self, arg);
		self.printer.println(" {");
		self.printer.indent();
		/* final */ let size: i32 = se.get_entries().size();
		for i in 0..size {
			self.lastSwitchEntry = (i == size - 1);
			se.get_entries().get(i).accept(self, arg);
		}
		self.printer.unindent();
		self.printer.print("}");
	}
	/// /// Prints a try-with-resources declaration as `let name: Type = init`
	/// /// (name keyword-escaped; a `var` resource takes its initializer's
	/// /// resolved type).
	fn print_resource(&self, decl: &com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr, arg: ()) /* thrown(java.lang.UnsupportedOperationException) */ {
		/* final */ let v: VariableDeclarator = decl.get_variables().get(0);
		self.printer.print("let ");
		self.printer.print(&Java2Rust::escape_keyword(&v.get_name().as_string()));
		self.printer.print(": ");
		if v.get_type() instanceof VarType && v.get_initializer().isPresent() {
			let r0 = 'try0: {
				/* final */ let ty: ResolvedType = v.get_initializer().get().calculate_resolved_type();
				if ty.is_reference_type() {
					self.printer.print(&self.transpiler.type_name(&match ty.as_reference_type() {
						Err(e) => break 'try0 Err(e),
						Ok(s) => s,
					}));
				}
				break 'try0 Ok(());
			};
			match r0 {
				Err(e @ Throwable) => {
					System::err.printf("In printResource: %s\n", &e.getLocalizedMessage());
				},
				Err(_) => (),
				Ok(_) => (),
			}
		} else {
			v.get_type().accept(self, arg);
		}
		self.printer.print(" = ");
		v.get_initializer().ifPresent(|i| i.accept(self, arg));
	}
	fn is_embedded_in_stmt(&self, n: &com::github::javaparser::ast::expr::unary_expr::UnaryExpr) -> bool {
		let parent: Node = n.get_parent_node().get();
		return !(parent instanceof ExpressionStmt) && !(parent instanceof ForStmt);
	}
	fn to_snake_if_necessary(&self, n: String) -> String {
		let name: String = self.transpiler.name_of(n);
		if name != null {
			return name;
		}
		return Java2Rust::escape_keyword(&Java2Rust::identifier(n));
	}
	fn replace_throws(&self, n: &com::github::javaparser::ast::body::method_declaration::MethodDeclaration, arg: (), type_string: String) {
		self.printer.start_comment();
		self.printer.comment("throws ");
		{
			/* final */ let mut i: Iterator<ReferenceType> = n.get_thrown_exceptions().iterator();
			while i.hasNext() {
				/* final */ let name: ReferenceType = i.next();
				name.accept(self, arg);
				if i.hasNext() {
					self.printer.comment(", ");
				}
			}
		}
		self.printer.end_comment();
		self.printer.print("Result<");
		self.printer.print(type_string);
		self.printer.print(", Rc<Exception>>");
	}
	fn encapsulate_if_not_block(&self, n: &com::github::javaparser::ast::stmt::statement::Statement, arg: ()) {
		if n instanceof BlockStmt {
			n.accept(self, arg);
		} else {
			self.printer.println("{");
			self.printer.indent();
			n.accept(self, arg);
			self.printer.unindent();
			self.printer.println();
			self.printer.print("}");
		}
	}
	fn print_arguments(&self, args: Vec<com::github::javaparser::ast::expr::expression::Expression>, arg: ()) {
		self.printer.print("(");
		if !com::github::javaparser::utils::utils::Utils::is_null_or_empty(args) {
			{
				/* final */ let mut i: Iterator<Expression> = args.iterator();
				while i.hasNext() {
					/* final */ let e: Expression = i.next();
					if e instanceof NameExpr {/* 
						Optional<Pair<TypeDescription, Node>> decl = idTracker.findDeclarationNodeFor(
							ne.getName()
								.asString(), ne);
						if (decl.isPresent() && decl.get().b != null) {
							final TypeDescription left = decl.get().a;
							if (left != null && (!left.clazz.isPrimitive() || left.getArrayCount() > 0)) {
								printer.print("&");
							}
						}
						 */ 
					} else if e instanceof MethodCallExpr {
						self.printer.print("&");
					}
					e.accept(self, arg);
					if i.hasNext() {
						self.printer.print(", ");
					}
				}
			}
		}
		self.printer.print(")");
	}
	fn print_body_unwrapped(&self, n: &com::github::javaparser::ast::stmt::statement::Statement, arg: ()) {
		if n instanceof BlockStmt {
			for /* final */ s in bs.get_statements() {
				s.accept(self, arg);
				self.printer.println();
			}
		} else {
			n.accept(self, arg);
			self.printer.println();
		}
	}
	fn print_orphan_comments_before_this_child_node(&self, node: &com::github::javaparser::ast::node::Node) /* thrown(java.lang.RuntimeException) */ {
		if node instanceof Comment {
			return;
		}
		if node.get_parent_node().isEmpty() {
			return;
		}
		let parent: Node = node.get_parent_node().get();
		let everything: Vec<Node> = LinkedList<Node>::new();
		everything.addAll(&parent.get_child_nodes());
		com::github::javaparser::utils::position_utils::PositionUtils::sort_by_begin_position(everything);
		let mut position_of_the_child: i32 = -1;
		for i in 0..everything.size() {
			if everything.get(i) == node {
				position_of_the_child = i;
			}
		}
		if position_of_the_child == -1 {
			return Err(RuntimeException::new(format!("My index not found!!! {node}")));
		}
		let mut position_of_previous_child: i32 = -1;
		{
			let mut i: i32 = position_of_the_child - 1;
			while i >= 0 && position_of_previous_child == -1 {
				if !(everything.get(i) instanceof Comment) {
					position_of_previous_child = i;
				}
				i -= 1;
			}
		}
		for i in position_of_previous_child + 1..position_of_the_child {
			let node_to_print: Node = everything.get(i);
			if !(node_to_print instanceof Comment) {
				return Err(RuntimeException::new(&"Expected comment, instead %s. Position of previous child: %d, position of child %d".formatted(&node_to_print.getClass(), position_of_previous_child, position_of_the_child)));
			}
			node_to_print.accept(self, null);
		}
	}
	fn print_orphan_comments_ending(&self, node: &com::github::javaparser::ast::node::Node) {
		let everything: Vec<Node> = LinkedList<Node>::new(&node.get_child_nodes());
		com::github::javaparser::utils::position_utils::PositionUtils::sort_by_begin_position(everything);
		if everything.isEmpty() {
			return;
		}
		let mut comments_at_end: i32 = 0;
		let mut finding_comments: bool = true;
		while finding_comments && comments_at_end < everything.size() {
			let last: Node = everything.get(everything.size() - 1 - comments_at_end);
			finding_comments = (last instanceof Comment);
			if finding_comments {
				comments_at_end += 1;
			}
		}
		for i in 0..comments_at_end {
			everything.get(everything.size() - comments_at_end + i).accept(self, null);
		}
	}
	fn accept_and_cut(&self, n: &com::github::javaparser::ast::node::Node, arg: ()) -> String {
		let mark: i32 = self.printer.push();
		n.accept(self, arg);
		let result: String = self.printer.get_mark(mark);
		self.printer.pop();
		return result;
	}
	fn default_value(&self, type_: String) -> String { match type_ {
	"f64" | "f32" => "0.0",
	"u64" | "u32" | "u16" | "u8" | "usize" | "i64" | "i32" | "i16" | "i8" => "0",
	"bool" => "false",
	_ => "None",
	} }
	fn get_array_declaration(&self, type_or_default_value: String, dims: Vec<String>) -> String {
		let sb: StringBuilder = StringBuilder::new();
		sb.append(type_or_default_value);
		/* Java */ java::util::Collections /**/::reverse(dims);
		for s in dims {
			sb.insert(0, "[");
			sb.append("; ").append(s).append("]");
		}
		/* Java */ java::util::Collections /**/::reverse(dims);
		return sb.toString();
	}
	fn print_java_comment(&self, javacomment: &com::github::javaparser::ast::comments::comment::Comment, arg: ()) {
		if javacomment != null {
			javacomment.accept(self, arg);
		}
	}
	fn replace_length_at_end(&self, field_access: String) -> String {
		if field_access.equals("length") {
			return "len()";
		}else {return field_access;
		}
	}
	fn gen_string_expr_sequence(&self, n: &com::github::javaparser::ast::expr::binary_expr::BinaryExpr) -> Vec<com::github::javaparser::ast::node::Node> {
		let result: Vec<Node> = ArrayList::new();
		if n.get_operator() == BinaryExpr::Operator::PLUS {
			self.gen_string_part(&n.get_left(), result);
			self.gen_string_part(&n.get_right(), result);
		} else {
			result.add(n);
			return result;
		}
		return result;
	}
	fn gen_string_part(&self, n: &com::github::javaparser::ast::node::Node, result: Vec<com::github::javaparser::ast::node::Node>) {
		if n instanceof BinaryExpr {
			result.addAll(&self.gen_string_expr_sequence((n as BinaryExpr)));
		} else {
			result.add(n);
		}
	}
	// Emits `format!("…")` for a `+` chain: string literals stay inline in the
	// format string, variable operands become named inline arguments `{ident}`
	// (complex expressions get a generated name, `{a0 = …}`) — D10.
	fn print_string_expression(&self, n: &com::github::javaparser::ast::expr::binary_expr::BinaryExpr, arg: ()) {
		let bin_chain: Vec<Node> = self.gen_string_expr_sequence(n);
		self.printer.print("format!(\"");
		let mut name_index: i32 = 0;
		for node in bin_chain {
			if node instanceof StringLiteralExpr {
				self.printer.print(&(node as StringLiteralExpr).get_value());
			} else {
				let rendered: String = self.accept_and_cut(node, arg);
				if rendered.matches("[a-z_][a-z0-9_]*") {
					self.printer.print(format!("{{rendered}}"));
				} else {
					self.printer.print(format!("{a{a0 = name_index += 1 /* check: UnaryExpr */} = {rendered}}"));
				}
			}
		}
		self.printer.print("\")");
	}
	fn is_float_in_siblings(&self, n: &com::github::javaparser::ast::node::Node) -> bool {
		if n == null || n.get_parent_node().isEmpty() {
			return false;
		}
		if self.stop_history_search(&n.get_parent_node().get()) {
			return false;
		}
		let siblings: Vec<Node> = n.get_parent_node().get().get_child_nodes();
		for sibling in siblings {//			if (idTracker.isFloat(sibling)) {
		//				return true;
		//			}
		}
		return false;
	}
	/*
		@Override
		public void visit(final IntegerLiteralMinValueExpr n, final Object arg) {
			printJavaComment(n.getComment(), arg);
			printer.print(n.getValue());
		}

		@Override
		public void visit(final LongLiteralMinValueExpr n, final Object arg) {
			printJavaComment(n.getComment(), arg);
			printer.print(n.getValue());
		}

		@Override
		public void visit(MultiTypeParameter n, Object arg) {
			printModifiers(n.getModifiers());

			Type type = n.getType();
			if (type != null) {
				type.accept(this, arg);
			}

			printer.print(" ");
			n
				.getId()
				.accept(this, arg);
		}

		@Override
		public void visit(final TypeDeclarationStmt n, final Object arg) {
			printJavaComment(n.getComment(), arg);
			n
				.getTypeDeclaration()
				.accept(this, arg);
		}
		 */
	fn is_float_in_history(&self, n: &com::github::javaparser::ast::node::Node) -> bool {
		if self.stop_history_search(n) {
			return false;
		}
		if n == null {
			return false;
		}
		if self.is_float_in_siblings(n) {
			return true;
		}
		//		} else {
		return self.is_float_in_history(&n.get_parent_node().orElse(null));
	//		}
	}
	/*
		@Override
		public void visit(final EmptyMemberDeclaration n, final Object arg) {
			printJavaComment(n.getComment(), arg);
			printer.print(";");
		}
		 */
	fn stop_history_search(&self, n: &com::github::javaparser::ast::node::Node) -> bool { n instanceof VariableDeclarator || n instanceof MethodCallExpr || n instanceof Statement || n instanceof ArrayAccessExpr }
}

impl RustVisitor {
	pub fn new(transpiler: &java2rust::java_transpiler::JavaTranspiler) -> java2rust::rust_visitor::RustVisitor {
		self.transpiler = transpiler;
	}

	fn description_of(op: &Operator) -> String {
		match op {
			Operator::Assign => "=",
			Operator::BinaryAnd => "&=",
			Operator::BinaryOr => "|=",
			Operator::Xor => "^=",
			Operator::Plus => "+=",
			Operator::Minus => "-=",
			Operator::Remainder => "%=",
			Operator::Divide => "/=",
			Operator::Multiply => "*=",
			Operator::LeftShift => "<<=",
			Operator::SignedRightShift => "/* signed */ >>=",
			Operator::UnsignedRightShift => "/* unsigned */ >>=",
		}
	}

	fn description_of(op: &Operator) -> String {
		match op {
			Operator::Or => "||",
			Operator::And => "&&",
			Operator::BinaryOr => "|",
			Operator::BinaryAnd => "&",
			Operator::Xor => "^",
			Operator::Equals => "==",
			Operator::NotEquals => "!=",
			Operator::Less => "<",
			Operator::Greater => ">",
			Operator::LessEquals => "<=",
			Operator::GreaterEquals => ">=",
			Operator::LeftShift => "<<",
			Operator::SignedRightShift => "/* signed */ >>",
			Operator::UnsignedRightShift => "/* unsigned */ >>",
			Operator::Plus => "+",
			Operator::Minus => "-",
			Operator::Multiply => "*",
			Operator::Divide => "/",
			Operator::Remainder => "%",
		}
	}

	/// /// True when the expression is a bare name resolving to an enum constant.
	fn is_enum_constant(e: &com::github::javaparser::ast::expr::expression::Expression) -> bool {
		if e == null || !e.is_name_expr() {
			return false;
		}
		let r0 = 'try0: {
			return match e.as_name_expr() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			}.resolve().is_enum_constant();
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ Throwable) => {
				return false;
			},
			Err(_) => {
				return false;
			},
			Ok(_) => {
				return match e.as_name_expr() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				}.resolve().is_enum_constant();
			}
		}
	}

	pub fn description_of(primitive: &Primitive) -> String {
		match primitive {
			Primitive::Boolean => "bool",
			Primitive::Byte => "i8",
			Primitive::Char => "char",
			Primitive::Double => "f64",
			Primitive::Float => "f32",
			Primitive::Int => "i32",
			Primitive::Long => "i64",
			Primitive::Short => "i16",
		}
	}

	/// /// Last `return` statement in a body, or null.
	fn last_return(stmts: Vec<com::github::javaparser::ast::stmt::statement::Statement>) -> com::github::javaparser::ast::stmt::return_stmt::ReturnStmt {
		let mut r: ReturnStmt = null;
		for s in stmts {
			if s instanceof ReturnStmt {
				r = rs;
			}
		}
		return r;
	}
}

impl com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for RustVisitor {}