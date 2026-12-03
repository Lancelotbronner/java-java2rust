use javaparser_core::com::github::javaparser::ast::array_creation_level::ArrayCreationLevel;
use javaparser_core::com::github::javaparser::ast::modifier::Modifier;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body;
use javaparser_core::com::github::javaparser::ast::comments;
use javaparser_core::com::github::javaparser::ast::expr;
use javaparser_core::com::github::javaparser::ast::stmt;
use javaparser_core::com::github::javaparser::ast::r#type;
use javaparser_core::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter;
use javaparser_core::com::github::javaparser::quality::not_null::NotNull;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use javaparser_symbol_solver_core::com::github::javaparser::symbolsolver::javaparsermodel::declarations;
use javaparser_symbol_solver_core::com::github::javaparser::symbolsolver::reflectionmodel::reflection_enum_constant_declaration::ReflectionEnumConstantDeclaration;
use commons_lang3::org::apache::commons::lang3::string_utils::StringUtils;
use commons_lang3::org::apache::commons::lang3::strings::Strings;
// use org::jspecify::annotations::NonNull;  // no such package in this run
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::util;
use java::util::stream::Collectors;
use javaparser_core::com::github::javaparser::utils::position_utils::PositionUtils::sortByBeginPosition;
use javaparser_core::com::github::javaparser::utils::utils::Utils::isNullOrEmpty;
use java::util::Collections::reverse;

pub trait RustVisitor: crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter {
	fn to_string(&self) -> java::lang::String;
	fn get_source(&self) -> java::lang::String;
	/// /// Whether an array value assigned here lands in a slice: the target resolves to a
	/// /// field, whose Java array type the model prints as `&[T]` ({@link TypeMapper.describe}).
	/// /// A local array variable is D4's `[T; _]` and an element assignment (`a[i] = …`) has no
	/// /// slice to land in, so both stay bare - as does a target the solver cannot answer.
	fn slice_target(&self, target: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression) -> bool;
	/// /// The type arguments of a type printed from source syntax: none for a JDK type — the
	/// /// assumed `java` crate mirrors JDK classes without Rust generic parameters, so
	/// /// `List<String>` there reads as a comparison (a declared position already prints
	/// /// `l: java::util::List` for the same reason) — and the source list for a class from
	/// /// the sources being transpiled, which really does declare a parameter (`pub struct
	/// /// Box<T>`). The qualified name decides: the resolved one when the solver answered,
	/// /// the written one ({@link ClassOrInterfaceType.getNameWithScope}) when it did not.
	fn print_type_args_unless_jdk(&mut self, n: &javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType, qualified: &java::lang::String, arg: &java::lang::Object);
	fn print_type_args(&mut self, args: &java::util::List, arg: &java::lang::Object);
	/// /// A ternary branch with side effects: `x++`/`x--` is an expression in Java
	/// /// (yields the old value), so it is inlined as "capture, mutate, yield the
	/// /// old value" — `let v = x; x += 1; v` — because Rust's `x += 1` is `()`.
	fn print_ternary_branch(&mut self, e: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, arg: &java::lang::Object);
	fn remove_plus_and_suffix(&self, value: &mut java::lang::String, search_strings: &[java::lang::CharSequence]) -> java::lang::String;
	/// /// The class a delegation statement constructs: the item itself for `this(…)`, the
	/// /// declared superclass for `super(…)` — the same name the subclass struct and its
	/// /// `base` field carry. Null when there is no such name (`java.lang.Object`, an
	/// /// outer-qualified invocation, an item the visitor was not given).
	fn constructor_target(&self, n: &javaparser_core::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt) -> java::lang::String;
	fn print_arguments(&mut self, args: &java::util::List, arg: &java::lang::Object);
	/// /// True for the enclosing declaration of a `super(…)` that has no `extends` clause,
	/// /// i.e. one whose superclass is `java.lang.Object`.
	fn declares_no_superclass(&self, n: &javaparser_core::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt) -> bool;
	fn is_name_expr(&self, e: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, var_name: &java::lang::String) -> bool;
	fn is_increment_of(&self, e: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, var_name: &java::lang::String) -> bool;
	fn is_decrement_of(&self, e: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, var_name: &java::lang::String) -> bool;
	/// /// Prints a tail-position switch expression as `match …` (arms indented
	/// /// one level), with a `return` prefix only when `withReturn`.
	fn print_tail_match(&mut self, se: &javaparser_core::com::github::javaparser::ast::expr::switch_expr::SwitchExpr, arg: &java::lang::Object, with_return: bool);
	/// /// Whether a `return` here hands back a slice: the rendered return type of the member
	/// /// ({@link FunctionInfo.returnType}, which carries the ` -> ` prefix) names one. Void and
	/// /// the thrown-comment form of it have no arrow, so they read as false.
	fn slice_return(&self) -> bool;
	/// /// Whether a `return;` here belongs to a constructor, which must yield the value it is
	/// /// building. Walking out to the constructor declaration - stopping at an inner function
	/// /// first, whose `return;` still belongs to a `-> ()` - keeps a lambda's or an anonymous
	/// /// class's bare return bare.
	fn valueless_return(&self, n: &javaparser_core::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt) -> bool;
	/// /// Prints a try-with-resources declaration as `let name: Type = init`
	/// /// (name keyword-escaped; a `var` resource takes its initializer's
	/// /// resolved type).
	fn print_resource(&mut self, decl: &javaparser_core::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr, arg: &java::lang::Object) /* thrown(java.lang.UnsupportedOperationException) */;
	/// /// A catch arm's filter, printed as the arm's guard (`Err(e) if <test> =>`) so a payload that fails the
	/// /// test falls to the next arm the way Java tries the next `catch`. The test is the assumed `java` crate's
	/// /// `instance_of::<T>(e)` free function — the same assumed declaration Java `instanceof` prints
	/// /// (visit(InstanceOfExpr)) — because a `match` cannot filter an arm by type: the `Err` payload has one type,
	/// /// so an unguarded arm swallows every exception. Two forms that LOOK like a filter and are not, measured
	/// /// with rustc: the `Err(e @ T)` printed before compiles past rustfmt but binds `T` as a second pattern
	/// /// (an `Err(_)` arm behind it is unreachable); an `Err(e) => if <test> {` arm compiles too, with the same
	/// /// unreachable warning, because the `if` is the arm's body, not a condition. One call per alternative of a
	/// /// multi-catch parameter's `UnionType` (`getElements()`), joined by `||`; the types print as in source syntax
	/// /// (D1), which is how a JDK type arrives bare.
	fn print_catch_filter(&mut self, t: &javaparser_core::com::github::javaparser::ast::r#type::r#type::Type, name: &java::lang::String, arg: &java::lang::Object);
	/// /// True if the local binding is mutated (assigned / ++ / --) anywhere in its
	/// /// enclosing block, so the `let` must be rendered `let mut`.
	fn is_local_mutated(&self, name_node: &javaparser_core::com::github::javaparser::ast::expr::simple_name::SimpleName) -> bool;
	fn is_embedded_in_stmt(&self, n: &javaparser_core::com::github::javaparser::ast::expr::unary_expr::UnaryExpr) -> bool;
	/// /// The temp an embedded postfix increment parks the old value in: the target's own name plus
	/// /// `_` (`index1` -> `index1_`) so the block reads like the variable it came from; a target without
	/// /// a plain name (a call, another index) falls back to `value_`.
	fn increment_temp(&self, n: &javaparser_core::com::github::javaparser::ast::expr::unary_expr::UnaryExpr) -> java::lang::String;
	fn to_snake_if_necessary(&self, n: &java::lang::String) -> java::lang::String;
	/// /// The name of the instance a member body reads `self` through. A constructor has no
	/// /// `self` - Rust has no binding for the value before it exists - so its body works on the
	/// /// local {@link ConstructorInfo.RECEIVER} that {@link ConstructorInfo.render} builds from
	/// /// a struct literal.
	fn receiver(&self) -> java::lang::String;
	/// /// WS7: prints an enum constant as `<Enum>::<Variant>`; the enum name
	/// /// comes from the registered IR item when available.
	fn print_enum_constant(&mut self, resolved: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration) /* thrown(java.lang.UnsupportedOperationException) */;
	fn encapsulate_if_not_block(&mut self, n: &javaparser_core::com::github::javaparser::ast::stmt::statement::Statement, arg: &java::lang::Object);
	/// /// How far up the composed superclass chain a field’s declaring class sits
	/// /// from the class being printed: 0 for its own field, n for n `base.` hops,
	/// /// -1 for a field of a class this one does not extend (printed bare).
	fn base_depth(&self, declaring_id: &java::lang::String) -> i32;
	/// /// The Java id of the type a resolved member was declared in, the way {@link StaticInfo}
	/// /// keys a static field: its declaring type. Null for the declaration kinds that have none.
	fn declaring_type(&self, value: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration) -> java::lang::String;
	/// /// How a static field of a registered item is reached. D-CONST splits the two shapes:
	/// /// a promoted constant is declared inside the item's `impl` block, so its path carries
	/// /// the item's name (`crate::p::A::C`); a `static` global is declared beside the item —
	/// /// Rust has no static inside `impl` — so its path stops at the module (`crate::p::f`).
	/// /// The root follows D-PATH: `crate::` while the declaring crate is the one being printed,
	/// /// that crate's name otherwise. Falls back to {@link memberPath} (an enum constant, a
	/// /// member this run registered a name for but no static info behind) so the caller keeps
	/// /// whatever path that spelling gives.
	fn static_field_path(&self, declaring_id: &java::lang::String, bare: &java::lang::String) -> java::lang::String;
	/// /// Where a member that is not a value is reached: a nested type prints at its own module-level
	/// /// location (D-T12 flattens member classes and nested enums into the file's module, so the
	/// /// registered id `A.B.E` has no `crate::A::B` namespace in front of it) and an enum variant
	/// /// prints under the enum's bare D1 name in the PascalCase spelling this run declared it with
	/// /// (WS7). Unregistered ids — a JDK type in another crate — fall through to null so the caller
	/// /// keeps printing the scope chain.
	fn member_type_path(&self, value: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration, bare: &java::lang::String) -> java::lang::String;
	/// /// The same, for a scope that resolved as a type rather than a value: the
	/// /// {@link visit(FieldAccessExpr, Object)} catch arm reaches here when javaparser cannot resolve
	/// /// the whole chain, so only the scope's type id is known and the member id must be rebuilt as
	/// /// `<owner id>.<member>` — the way {@link JavaPreanalyzer} registers a nested type.
	fn type_member_path(&self, owner_id: &java::lang::String, bare: &java::lang::String) -> java::lang::String;
	/// /// The registered name of a member, when that name is a path: a member id (`<owner id>.<member>`) is
	/// /// registered under its declaring type’s path plus the member (see
	/// /// {@link JavaPreanalyzer#visit(VariableDeclarator, Object)}), so the path already names the scope —
	/// /// printing the scope as well splices the crate root into the middle of it. An id registered with
	/// /// the bare member name (D1 enums, instance fields) keeps printing `<scope>.<member>`.
	fn member_path(&self, id: &java::lang::String, bare: &java::lang::String) -> java::lang::String;
	/// /// How a constant of a registered enum is reached: `enum <Name> { PascalCase... }` declares the
	/// /// variants, so a reference spells the enum's registered name plus {@link TypeInfo}'s stored
	/// /// spelling — never the Java constant's raw `SCREAMING_CASE` name, which compiles against a
	/// /// variant that does not exist. Null when the owner has no such variant (then it was not an
	/// /// enum constant of a transpiled enum).
	fn variant_path(&self, enum_id: &java::lang::String, bare: &java::lang::String) -> java::lang::String;
	fn print_body_unwrapped(&mut self, n: &javaparser_core::com::github::javaparser::ast::stmt::statement::Statement, arg: &java::lang::Object);
	fn print_orphan_comments_before_this_child_node(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) /* thrown(java.lang.RuntimeException) */;
	fn print_orphan_comments_ending(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node);
	fn accept_and_cut(&self, n: &javaparser_core::com::github::javaparser::ast::node::Node, arg: &java::lang::Object) -> java::lang::String;
	fn default_value(&self, r#type: &java::lang::String) -> java::lang::String;
	/// /// One bracket pair per Java dimension, `typeOrDefaultValue` at the leaf: `new int[2][3]`
	/// /// -> `[[0; 3]; 2]`. Used for both D4's declared type (with `_` sizes) and Java's default
	/// /// element value; the slice reference a slice site wants belongs to the printing site, not
	/// /// here ({@link sliceSite}).
	fn get_array_declaration(&self, type_or_default_value: &java::lang::String, dims: &java::util::List) -> java::lang::String;
	fn print_java_comment(&self, javacomment: &javaparser_core::com::github::javaparser::ast::comments::comment::Comment, arg: &java::lang::Object);
	/// /// How an item prints as a static call receiver: its D-PATH type path (`crate::p::A`),
	/// /// the same description a resolved static call gets from
	/// /// {@link TypeMapper.describe} of `resolved.declaringType()`. Null when the owner has
	/// /// nothing registered to describe (an anonymous class with no id).
	fn type_receiver(&self, owner: &crate::java2rust::rust_item::RustItem) -> java::lang::String;
	/// /// Prints a non-type call scope (receiver) through its normal visitor
	/// /// path — simple names get snake_cased (`x_a_a`), `System.out`/`this.x`
	/// /// print unchanged. Type scopes (static calls) use printTypeScope instead.
	fn print_scope(&self, scope: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, arg: &java::lang::Object);
	/// /// D2: a type scope on a static call strips to the simple name
	/// /// (`java.util.List::of` → `List::of`). JavaParser parses dotted scopes
	/// /// as FieldAccessExprs, and `FieldAccessExpr.resolve()` does not solve
	/// /// package-qualified names, so the caller decides "this scope is a type"
	/// /// from the resolved call (static + explicit scope) instead.
	fn print_type_scope(&mut self, scope: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, arg: &java::lang::Object);
	/// /// The full dotted name of a NameExpr / nested-FieldAccessExpr
	/// /// expression (`java.util.List`), or null if the expression is some
	/// /// other shape.
	fn full_dotted_name(&self, e: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression) -> java::lang::String;
	/// /// The methods this run registered that an unqualified call here could mean: every
	/// /// method named here with this many arguments, declared by the enclosing member’s type
	/// /// or one of its supertypes. javaparser’s own candidate list is walked in the JVM’s
	/// /// identity-hash order, so which entry of it a launch reaches is not a fact that
	/// /// survives two launches; this list is (see {@link propagates}, {@link report}).
	fn candidates(&self, n: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr) -> java::util::List;
	/// /// Which item a call's receiver belongs to: the type the call sits in when it is written
	/// /// without a scope - or through `super`, whose chain already holds the composed supertypes
	/// /// ({@link RustData.enclosingItem}) - else the item the scope's own type was registered as
	/// /// ({@link NameRegistry.item}, keyed by qualified name; {@link RustItem}). A scope whose
	/// /// type this run never declared - a JDK or dependency type - has no item: nothing here
	/// /// can out-name that call, so javaparser's answer stands.
	fn receiver_item(&self, n: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr) -> crate::java2rust::rust_item::RustItem;
	/// /// D-DET: which error an unqualified call propagates, decided without javaparser.
	/// /// javaparser’s most-applicable pass walks an overloaded call’s candidates in
	/// /// identity-hash order, so one call site resolves to a throwing overload in one launch and
	/// /// reports ambiguity in the next — and the printed `?` moves with the answer (measured
	/// /// 2026-11-05 on an unchanged tree: `ArrayUtils.removeElement` and `addFirst` print
	/// /// `remove(array, index)?` / `insert(0, array, element)?` in some launches and bare in
	/// /// others). The call propagates when every candidate propagates — the answer any
	/// /// plausible target gives; where they disagree, no `?`. Where nothing is registered to
	/// /// decide between (a receiver this run never declared), javaparser’s answer is kept.
	fn propagates(&self, n: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr, javaparser: &java::util::Set) -> java::util::Set;
	/// /// D-T12-2: renders a single-abstract-method anonymous class as a
	/// /// closure; the SAM method's body statements become the closure body.
	fn print_anon_closure(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr, arg: &java::lang::Object);
	fn stop_history_search(&self, n: &javaparser_core::com::github::javaparser::ast::node::Node) -> bool;
}

pub struct RustVisitor {
	base: crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter,
	transpiler: crate::java2rust::java_transpiler::JavaTranspiler,
	printer: crate::java2rust::rust_printer::RustPrinter,
	try_block: java::util::Stack,
	item: crate::java2rust::rust_item::RustItem,
	method: crate::java2rust::function_info::FunctionInfo,
	slice_site: bool,
	is_var_decl_stmt: bool,
	is_mutating: bool,
	last_switch_entry: bool,
	array_declaration: bool,
}

impl crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter for RustVisitor {
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
	fn visit(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &java::lang::Object) {
		self.print_java_comment(&n.get_comment().orElse(null), arg);
		n.get_name().accept(self, arg);
		self.printer.print("[");
		n.get_index().accept(self, arg);
		self.printer.print("]");
	}
}

impl crate::java2rust::rust_visitor::RustVisitor for RustVisitor {
	fn to_string(&self) -> java::lang::String { self.printer.to_string() }
	fn get_source(&self) -> java::lang::String { self.printer.get_source() }
	/// /// Whether an array value assigned here lands in a slice: the target resolves to a
	/// /// field, whose Java array type the model prints as `&[T]` ({@link TypeMapper.describe}).
	/// /// A local array variable is D4's `[T; _]` and an element assignment (`a[i] = …`) has no
	/// /// slice to land in, so both stay bare - as does a target the solver cannot answer.
	fn slice_target(&self, target: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression) -> bool {
		/* final */ let mut value: ResolvedValueDeclaration;
		let r0 = 'try0: {
			value = match target {
			/* TypePatternExprFieldAccessExpr fa
			*/  => fa.resolve(),
			/* TypePatternExprNameExpr ne
			*/  => ne.resolve(),
			_ => null,
			};
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<RuntimeException>(e) || java::lang::instance_of::<StackOverflowError>(e) => {
				// The target does not resolve: leave the value as printed.
				return false;
			},
			Err(_) => {
				// The target does not resolve: leave the value as printed.
				return false;
			},
			Ok(_) => (),
		}
		if value == null || !value.is_field() {
			return false;
		}
		return match value.as_field() {
			Err(e) => break 'try0 Err(e),
			Ok(s) => s,
		}.get_type().is_array();
	}
	/// /// The type arguments of a type printed from source syntax: none for a JDK type — the
	/// /// assumed `java` crate mirrors JDK classes without Rust generic parameters, so
	/// /// `List<String>` there reads as a comparison (a declared position already prints
	/// /// `l: java::util::List` for the same reason) — and the source list for a class from
	/// /// the sources being transpiled, which really does declare a parameter (`pub struct
	/// /// Box<T>`). The qualified name decides: the resolved one when the solver answered,
	/// /// the written one ({@link ClassOrInterfaceType.getNameWithScope}) when it did not.
	fn print_type_args_unless_jdk(&mut self, n: &javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType, qualified: &java::lang::String, arg: &java::lang::Object) {
		if self.transpiler.typeMapper.is_jdk(qualified) || n.is_using_diamond_operator() {
			return;
		}
		if n.get_type_arguments().isPresent() {
			self.print_type_args(&n.get_type_arguments().get(), arg);
		}
	}
	fn print_type_args(&mut self, args: &java::util::List, arg: &java::lang::Object) {
		if !javaparser_core::com::github::javaparser::utils::utils::Utils::is_null_or_empty(args) {
			self.printer.print("<");
			{
				/* final */ let mut i: Iterator = args.iterator();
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
	/// /// A ternary branch with side effects: `x++`/`x--` is an expression in Java
	/// /// (yields the old value), so it is inlined as "capture, mutate, yield the
	/// /// old value" — `let v = x; x += 1; v` — because Rust's `x += 1` is `()`.
	fn print_ternary_branch(&mut self, e: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, arg: &java::lang::Object) {
		if java::lang::instance_of::<UnaryExpr>(e) {
			/* final */ let op: Operator = ue.get_operator();
			if op == javaparser_core::com::github::javaparser::ast::expr::unary_expr::Operator::PostfixIncrement || op == javaparser_core::com::github::javaparser::ast::expr::unary_expr::Operator::PrefixIncrement || op == javaparser_core::com::github::javaparser::ast::expr::unary_expr::Operator::PostfixDecrement || op == javaparser_core::com::github::javaparser::ast::expr::unary_expr::Operator::PrefixDecrement {
				self.printer.print("let v = ");
				ue.get_expression().accept(self, arg);
				self.printer.print("; ");
				ue.get_expression().accept(self, arg);
				self.printer.print(if op == javaparser_core::com::github::javaparser::ast::expr::unary_expr::Operator::PostfixIncrement || op == javaparser_core::com::github::javaparser::ast::expr::unary_expr::Operator::PrefixIncrement { " += 1; v" } else { " -= 1; v" });
				return;
			}
		}
		e.accept(self, arg);
	}
	fn remove_plus_and_suffix(&self, value: &mut java::lang::String, search_strings: &[java::lang::CharSequence]) -> java::lang::String {
		if value.startsWith("+") {
			value = value.substring(1);
		}
		if value.startsWith(".") {
			value = "0" + value;
		}
		if commons_lang3::org::apache::commons::lang3::strings::CS.ends_with_any(value, search_strings) {
			value = value.substring(0, value.length() - 1);
		}
		if value.endsWith(".") {
			value = value + "0";
		}
		value = value.replace("d.", ".");
		return value;
	}
	/// /// The class a delegation statement constructs: the item itself for `this(…)`, the
	/// /// declared superclass for `super(…)` — the same name the subclass struct and its
	/// /// `base` field carry. Null when there is no such name (`java.lang.Object`, an
	/// /// outer-qualified invocation, an item the visitor was not given).
	fn constructor_target(&self, n: &javaparser_core::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt) -> java::lang::String {
		if self.item == null || n.get_expression().isPresent() {
			unimplemented!();
		}
		if n.is_this() {
			return self.item.name;
		}
		if !(java::lang::instance_of::<ClassOrInterfaceDeclaration>(self.item.java)) || d.get_extended_types().is_empty() {
			unimplemented!();
		}
		return d.get_extended_types().get(0).get_name().as_string();
	}
	fn print_arguments(&mut self, args: &java::util::List, arg: &java::lang::Object) {
		self.printer.print("(");
		if !javaparser_core::com::github::javaparser::utils::utils::Utils::is_null_or_empty(args) {
			{
				/* final */ let mut i: Iterator = args.iterator();
				while i.hasNext() {
					/* final */ let e: Expression = i.next();
					if java::lang::instance_of::<MethodCallExpr>(e) {
						self.printer.print("&");
					}
					// A parameter of an array type is declared `&[T]`, so an array value that is a
					// call argument prints as a reference; see {@link sliceSite}.
					self.slice_site = java::lang::instance_of::<ArrayCreationExpr>(e) || java::lang::instance_of::<ArrayInitializerExpr>(e);
					e.accept(self, arg);
					self.slice_site = false;
					if i.hasNext() {
						self.printer.print(", ");
					}
				}
			}
		}
		self.printer.print(")");
	}
	/// /// True for the enclosing declaration of a `super(…)` that has no `extends` clause,
	/// /// i.e. one whose superclass is `java.lang.Object`.
	fn declares_no_superclass(&self, n: &javaparser_core::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt) -> bool { self.item != null && java::lang::instance_of::<ClassOrInterfaceDeclaration>(self.item.java) && d.get_extended_types().is_empty() }
	fn is_name_expr(&self, e: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, var_name: &java::lang::String) -> bool { java::lang::instance_of::<NameExpr>(e) && ne.get_name_as_string().equals(var_name) }
	fn is_increment_of(&self, e: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, var_name: &java::lang::String) -> bool { java::lang::instance_of::<UnaryExpr>(e) && (ue.get_operator() == javaparser_core::com::github::javaparser::ast::expr::unary_expr::Operator::PostfixIncrement || ue.get_operator() == javaparser_core::com::github::javaparser::ast::expr::unary_expr::Operator::PrefixIncrement) && self.is_name_expr(&ue.get_expression(), var_name) }
	fn is_decrement_of(&self, e: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, var_name: &java::lang::String) -> bool { java::lang::instance_of::<UnaryExpr>(e) && (ue.get_operator() == javaparser_core::com::github::javaparser::ast::expr::unary_expr::Operator::PostfixDecrement || ue.get_operator() == javaparser_core::com::github::javaparser::ast::expr::unary_expr::Operator::PrefixDecrement) && self.is_name_expr(&ue.get_expression(), var_name) }
	/// /// Prints a tail-position switch expression as `match …` (arms indented
	/// /// one level), with a `return` prefix only when `withReturn`.
	fn print_tail_match(&mut self, se: &javaparser_core::com::github::javaparser::ast::expr::switch_expr::SwitchExpr, arg: &java::lang::Object, with_return: bool) {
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
	/// /// Whether a `return` here hands back a slice: the rendered return type of the member
	/// /// ({@link FunctionInfo.returnType}, which carries the ` -> ` prefix) names one. Void and
	/// /// the thrown-comment form of it have no arrow, so they read as false.
	fn slice_return(&self) -> bool {
		/* final */ let r#type: String = if self.method != null { self.method.returnType } else { null };
		if r#type == null {
			return false;
		}
		/* final */ let arrow: i32 = r#type.lastIndexOf("-> ");
		return arrow >= 0 && r#type.substring(arrow + 3).startsWith("&[");
	}
	/// /// Whether a `return;` here belongs to a constructor, which must yield the value it is
	/// /// building. Walking out to the constructor declaration - stopping at an inner function
	/// /// first, whose `return;` still belongs to a `-> ()` - keeps a lambda's or an anonymous
	/// /// class's bare return bare.
	fn valueless_return(&self, n: &javaparser_core::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt) -> bool {
		if n.get_expression().isPresent() {
			return false;
		}
		/* final */ let ctor: ConstructorInfo = if java::lang::instance_of::<ConstructorInfo>(self.method) { info } else { null };
		if ctor == null {
			return false;
		}
		{
			let mut parent: Node = n.get_parent_node().orElse(null);
			while parent != null {
				if parent == ctor.java {
					return true;
				}
				if java::lang::instance_of::<LambdaExpr>(parent) || java::lang::instance_of::<ObjectCreationExpr>(parent) || java::lang::instance_of::<MethodDeclaration>(parent) || java::lang::instance_of::<InitializerDeclaration>(parent) {
					return false;
				}
				parent = parent.get_parent_node().orElse(null);
			}
		}
		return false;
	}
	/// /// Prints a try-with-resources declaration as `let name: Type = init`
	/// /// (name keyword-escaped; a `var` resource takes its initializer's
	/// /// resolved type).
	fn print_resource(&mut self, decl: &javaparser_core::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr, arg: &java::lang::Object) /* thrown(java.lang.UnsupportedOperationException) */ {
		/* final */ let v: VariableDeclarator = decl.get_variables().get(0);
		self.printer.print("let ");
		self.printer.print(&Java2Rust::escape_keyword(&v.get_name().as_string()));
		self.printer.print(": ");
		if java::lang::instance_of::<VarType>(v.get_type()) && v.get_initializer().isPresent() {
			let r0 = 'try0: {
				/* final */ let ty: ResolvedType = v.get_initializer().get().calculate_resolved_type();
				if ty.is_reference_type() {
					self.printer.print(&self.transpiler.typeMapper.type_name(&match ty.as_reference_type() {
						Err(e) => break 'try0 Err(e),
						Ok(s) => s,
					}));
				}
				break 'try0 Ok(());
			};
			match r0 {
				Err(e) if java::lang::instance_of::<RuntimeException>(e) || java::lang::instance_of::<StackOverflowError>(e) => {
					self.transpiler.diagnostics.error(&"Cannot resolve this resource's type: %s".formatted(&Diagnostics::reason(e)), v);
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
	/// /// A catch arm's filter, printed as the arm's guard (`Err(e) if <test> =>`) so a payload that fails the
	/// /// test falls to the next arm the way Java tries the next `catch`. The test is the assumed `java` crate's
	/// /// `instance_of::<T>(e)` free function — the same assumed declaration Java `instanceof` prints
	/// /// (visit(InstanceOfExpr)) — because a `match` cannot filter an arm by type: the `Err` payload has one type,
	/// /// so an unguarded arm swallows every exception. Two forms that LOOK like a filter and are not, measured
	/// /// with rustc: the `Err(e @ T)` printed before compiles past rustfmt but binds `T` as a second pattern
	/// /// (an `Err(_)` arm behind it is unreachable); an `Err(e) => if <test> {` arm compiles too, with the same
	/// /// unreachable warning, because the `if` is the arm's body, not a condition. One call per alternative of a
	/// /// multi-catch parameter's `UnionType` (`getElements()`), joined by `||`; the types print as in source syntax
	/// /// (D1), which is how a JDK type arrives bare.
	fn print_catch_filter(&mut self, t: &javaparser_core::com::github::javaparser::ast::r#type::r#type::Type, name: &java::lang::String, arg: &java::lang::Object) {
		self.printer.print("if ");
		if java::lang::instance_of::<UnionType>(t) {
			let mut first: bool = true;
			for /* final */ alternative in union.get_elements() {
				if !first {
					self.printer.print(" || ");
				}
				first = false;
				self.printer.print("java::lang::instance_of::<");
				alternative.accept(self, arg);
				self.printer.print(">(");
				self.printer.print(name);
				self.printer.print(")");
			}
			return;
		}
		self.printer.print("java::lang::instance_of::<");
		t.accept(self, arg);
		self.printer.print(">(");
		self.printer.print(name);
		self.printer.print(")");
	}
	/// /// True if the local binding is mutated (assigned / ++ / --) anywhere in its
	/// /// enclosing block, so the `let` must be rendered `let mut`.
	fn is_local_mutated(&self, name_node: &javaparser_core::com::github::javaparser::ast::expr::simple_name::SimpleName) -> bool {
		let name: String = name_node.get_identifier();
		let mut scope: Node = name_node;
		while scope != null && !(java::lang::instance_of::<BlockStmt>(scope)) scope = scope.get_parent_node().orElse(null);
		if scope == null {
			return false;
		}
		return !scope.find_all(java::lang::class_of::<Node>(), |node| (java::lang::instance_of::<AssignExpr>(node) && self.is_name_expr(&a.get_target(), name)) || (java::lang::instance_of::<UnaryExpr>(node) && (u.get_operator() == javaparser_core::com::github::javaparser::ast::expr::unary_expr::Operator::PrefixIncrement || u.get_operator() == javaparser_core::com::github::javaparser::ast::expr::unary_expr::Operator::PrefixDecrement || u.get_operator() == javaparser_core::com::github::javaparser::ast::expr::unary_expr::Operator::PostfixIncrement || u.get_operator() == javaparser_core::com::github::javaparser::ast::expr::unary_expr::Operator::PostfixDecrement) && self.is_name_expr(&u.get_expression(), name)))?.isEmpty();
	}
	fn is_embedded_in_stmt(&self, n: &javaparser_core::com::github::javaparser::ast::expr::unary_expr::UnaryExpr) -> bool {
		let parent: Node = n.get_parent_node().get();
		return !(java::lang::instance_of::<ExpressionStmt>(parent)) && !(java::lang::instance_of::<ForStmt>(parent));
	}
	/// /// The temp an embedded postfix increment parks the old value in: the target's own name plus
	/// /// `_` (`index1` -> `index1_`) so the block reads like the variable it came from; a target without
	/// /// a plain name (a call, another index) falls back to `value_`.
	fn increment_temp(&self, n: &javaparser_core::com::github::javaparser::ast::expr::unary_expr::UnaryExpr) -> java::lang::String {
		/* final */ let target: Expression = n.get_expression();
		let mut name: String = "value";
		if java::lang::instance_of::<NameExpr>(target) {
			name = ne.get_name_as_string();
		}else if java::lang::instance_of::<FieldAccessExpr>(target) {
			name = fa.get_name_as_string();
		}
		return Java2Rust::identifier(name) + "_";
	}
	fn to_snake_if_necessary(&self, n: &java::lang::String) -> java::lang::String {
		let name: String = self.transpiler.registry.name_of(n);
		if name != null {
			return name;
		}
		return Java2Rust::escape_keyword(&Java2Rust::identifier(n));
	}
	/// /// The name of the instance a member body reads `self` through. A constructor has no
	/// /// `self` - Rust has no binding for the value before it exists - so its body works on the
	/// /// local {@link ConstructorInfo.RECEIVER} that {@link ConstructorInfo.render} builds from
	/// /// a struct literal.
	fn receiver(&self) -> java::lang::String { if java::lang::instance_of::<ConstructorInfo>(self.method) { crate::java2rust::constructor_info::ConstructorInfo::RECEIVER } else { "self" } }
	/// /// WS7: prints an enum constant as `<Enum>::<Variant>`; the enum name
	/// /// comes from the registered IR item when available.
	fn print_enum_constant(&mut self, resolved: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration) /* thrown(java.lang.UnsupportedOperationException) */ {
		let r0 = 'try0: {
			let id: String = match resolved.get_type().as_reference_type() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			}.get_id();
			let item: RustItem = self.transpiler.registry.item(id);
			if item != null {
				self.printer.print(item.name);
				self.printer.print("::");
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(t) if java::lang::instance_of::<RuntimeException>(t) || java::lang::instance_of::<StackOverflowError>(t) => {
				self.transpiler.diagnostics.error(&"Cannot find the enum this constant belongs to: %s".formatted(&Diagnostics::reason(t)));
			},
			Err(_) => (),
			Ok(_) => (),
		}
		self.printer.print(&Java2Rust::to_pascal_case(&resolved.get_name()));
	}
	fn encapsulate_if_not_block(&mut self, n: &javaparser_core::com::github::javaparser::ast::stmt::statement::Statement, arg: &java::lang::Object) {
		if java::lang::instance_of::<BlockStmt>(n) {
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
	/// /// How far up the composed superclass chain a field’s declaring class sits
	/// /// from the class being printed: 0 for its own field, n for n `base.` hops,
	/// /// -1 for a field of a class this one does not extend (printed bare).
	fn base_depth(&self, declaring_id: &java::lang::String) -> i32 {
		let r0 = 'try0: {
			if Objects::equals(&self.item.id(), declaring_id) {
				return 0;
			}
			let mut depth: i32 = 1;
			for sup in TypeInfo::supers(&match self.item.resolved.as_class() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			}, self.transpiler) {
				if Objects::equals(&sup.id(), declaring_id) {
					return depth;
				}
				depth += 1;
			}
			return -1;
			break 'try0 Ok(());
		};
		match r0 {
			Err(t) if java::lang::instance_of::<RuntimeException>(t) || java::lang::instance_of::<StackOverflowError>(t) => {
				return -1;
			},
			Err(_) => {
				return -1;
			},
			Ok(_) => {
				return -1;
			}
		}
	}
	/// /// The Java id of the type a resolved member was declared in, the way {@link StaticInfo}
	/// /// keys a static field: its declaring type. Null for the declaration kinds that have none.
	fn declaring_type(&self, value: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration) -> java::lang::String {
		if !value.is_field() {
			unimplemented!();
		}
		return value.as_field()?.declaring_type().get_id();
	}
	/// /// How a static field of a registered item is reached. D-CONST splits the two shapes:
	/// /// a promoted constant is declared inside the item's `impl` block, so its path carries
	/// /// the item's name (`crate::p::A::C`); a `static` global is declared beside the item —
	/// /// Rust has no static inside `impl` — so its path stops at the module (`crate::p::f`).
	/// /// The root follows D-PATH: `crate::` while the declaring crate is the one being printed,
	/// /// that crate's name otherwise. Falls back to {@link memberPath} (an enum constant, a
	/// /// member this run registered a name for but no static info behind) so the caller keeps
	/// /// whatever path that spelling gives.
	fn static_field_path(&self, declaring_id: &java::lang::String, bare: &java::lang::String) -> java::lang::String {
		/* final */ let owner: RustItem = self.transpiler.registry.item(declaring_id);
		if owner != null {
			for field in owner.statics {
				if field.name.equals(bare) {
					// Asked, not read: `isConst` is only filled in by {@link StaticInfo.analyze},
					// and a reference printed before that leaves it false — the reference would then
					// point at the module while the same static's own declaration prints a `const`
					// inside the item. {@link StaticInfo.promotable} is the predicate that decides
					// the declaration and caches its answer, so both spellings agree.
					/* final */ let constant: bool = field.promotable(self.transpiler);
					/* final */ let same_crate: bool = self.transpiler.registry.printing == null || owner.module.crate.name.equals(self.transpiler.registry.printing);
					/* final */ let path: String = if constant { (if same_crate { owner.path() } else { owner.absolute_path() }) } else { (if same_crate { owner.module.path.to_string() } else { owner.module.absolute.to_string() }) };
					return "%s::%s".formatted(path, field.name);
				}
			}
		}
		return self.member_path(&"%s.%s".formatted(declaring_id, bare), bare);
	}
	/// /// Where a member that is not a value is reached: a nested type prints at its own module-level
	/// /// location (D-T12 flattens member classes and nested enums into the file's module, so the
	/// /// registered id `A.B.E` has no `crate::A::B` namespace in front of it) and an enum variant
	/// /// prints under the enum's bare D1 name in the PascalCase spelling this run declared it with
	/// /// (WS7). Unregistered ids — a JDK type in another crate — fall through to null so the caller
	/// /// keeps printing the scope chain.
	fn member_type_path(&self, value: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration, bare: &java::lang::String) -> java::lang::String {
		if value.is_type() {
			return self.transpiler.registry.name_of(&value.as_type()?.get_id());
		}
		if !value.is_enum_constant() {
			unimplemented!();
		}
		return self.variant_path(&value.get_type().as_reference_type()?.get_id(), bare);
	}
	/// /// The same, for a scope that resolved as a type rather than a value: the
	/// /// {@link visit(FieldAccessExpr, Object)} catch arm reaches here when javaparser cannot resolve
	/// /// the whole chain, so only the scope's type id is known and the member id must be rebuilt as
	/// /// `<owner id>.<member>` — the way {@link JavaPreanalyzer} registers a nested type.
	fn type_member_path(&self, owner_id: &java::lang::String, bare: &java::lang::String) -> java::lang::String {
		/* final */ let member: String = "%s.%s".formatted(owner_id, bare);
		if self.transpiler.registry.item(member) != null {
			return self.transpiler.registry.name_of(member);
		}
		return self.variant_path(owner_id, bare);
	}
	/// /// The registered name of a member, when that name is a path: a member id (`<owner id>.<member>`) is
	/// /// registered under its declaring type’s path plus the member (see
	/// /// {@link JavaPreanalyzer#visit(VariableDeclarator, Object)}), so the path already names the scope —
	/// /// printing the scope as well splices the crate root into the middle of it. An id registered with
	/// /// the bare member name (D1 enums, instance fields) keeps printing `<scope>.<member>`.
	fn member_path(&self, id: &java::lang::String, bare: &java::lang::String) -> java::lang::String {
		/* final */ let found: String = self.transpiler.registry.name_of(id);
		return if found != null && !found.equals(bare) { found } else { null };
	}
	/// /// How a constant of a registered enum is reached: `enum <Name> { PascalCase... }` declares the
	/// /// variants, so a reference spells the enum's registered name plus {@link TypeInfo}'s stored
	/// /// spelling — never the Java constant's raw `SCREAMING_CASE` name, which compiles against a
	/// /// variant that does not exist. Null when the owner has no such variant (then it was not an
	/// /// enum constant of a transpiled enum).
	fn variant_path(&self, enum_id: &java::lang::String, bare: &java::lang::String) -> java::lang::String {
		/* final */ let owner: RustItem = self.transpiler.registry.item(enum_id);
		if owner == null {
			unimplemented!();
		}
		/* final */ let variant: String = Java2Rust::to_pascal_case(bare);
		if !owner.info.constants.contains(variant) {
			unimplemented!();
		}
		/* final */ let path: String = self.transpiler.registry.name_of(enum_id);
		return "%s::%s".formatted(if path == null { owner.name } else { path }, variant);
	}
	fn print_body_unwrapped(&mut self, n: &javaparser_core::com::github::javaparser::ast::stmt::statement::Statement, arg: &java::lang::Object) {
		if java::lang::instance_of::<BlockStmt>(n) {
			for /* final */ s in bs.get_statements() {
				s.accept(self, arg);
				self.printer.println();
			}
		} else {
			n.accept(self, arg);
			self.printer.println();
		}
	}
	fn print_orphan_comments_before_this_child_node(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) /* thrown(java.lang.RuntimeException) */ {
		if java::lang::instance_of::<Comment>(node) {
			return;
		}
		if node.get_parent_node().isEmpty() {
			return;
		}
		let parent: Node = node.get_parent_node().get();
		let everything: List = LinkedList::new();
		everything.addAll(&parent.get_child_nodes());
		javaparser_core::com::github::javaparser::utils::position_utils::PositionUtils::sort_by_begin_position(everything);
		let mut position_of_the_child: i32 = -1;
		for i in 0..everything.size() {
			if everything.get(i) == node {
				position_of_the_child = i;
			}
		}
		if position_of_the_child == -1 {
			return Err(RuntimeException::new("My index not found!!! " + node));
		}
		let mut position_of_previous_child: i32 = -1;
		{
			let mut i: i32 = position_of_the_child - 1;
			while i >= 0 && position_of_previous_child == -1 {
				if !(java::lang::instance_of::<Comment>(everything.get(i))) {
					position_of_previous_child = i;
				}
				i -= 1;
			}
		}
		for i in position_of_previous_child + 1..position_of_the_child {
			let node_to_print: Node = everything.get(i);
			if !(java::lang::instance_of::<Comment>(node_to_print)) {
				return Err(RuntimeException::new(&"Expected comment, instead %s. Position of previous child: %d, position of child %d".formatted(&node_to_print.getClass(), position_of_previous_child, position_of_the_child)));
			}
			node_to_print.accept(self, null);
		}
	}
	fn print_orphan_comments_ending(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) {
		let everything: List = LinkedList::new(&node.get_child_nodes());
		javaparser_core::com::github::javaparser::utils::position_utils::PositionUtils::sort_by_begin_position(everything);
		if everything.isEmpty() {
			return;
		}
		let mut comments_at_end: i32 = 0;
		let mut finding_comments: bool = true;
		while finding_comments && comments_at_end < everything.size() {
			let last: Node = everything.get(everything.size() - 1 - comments_at_end);
			finding_comments = (java::lang::instance_of::<Comment>(last));
			if finding_comments {
				comments_at_end += 1;
			}
		}
		for i in 0..comments_at_end {
			everything.get(everything.size() - comments_at_end + i).accept(self, null);
		}
	}
	fn accept_and_cut(&self, n: &javaparser_core::com::github::javaparser::ast::node::Node, arg: &java::lang::Object) -> java::lang::String {
		let mark: i32 = self.printer.push();
		n.accept(self, arg);
		let result: String = self.printer.get_mark(mark);
		self.printer.pop();
		return result;
	}
	fn default_value(&self, r#type: &java::lang::String) -> java::lang::String { match r#type {
	"f64" | "f32" => "0.0",
	"u64" | "u32" | "u16" | "u8" | "usize" | "i64" | "i32" | "i16" | "i8" => "0",
	"bool" => "false",
	_ => "None",
	} }
	/// /// One bracket pair per Java dimension, `typeOrDefaultValue` at the leaf: `new int[2][3]`
	/// /// -> `[[0; 3]; 2]`. Used for both D4's declared type (with `_` sizes) and Java's default
	/// /// element value; the slice reference a slice site wants belongs to the printing site, not
	/// /// here ({@link sliceSite}).
	fn get_array_declaration(&self, type_or_default_value: &java::lang::String, dims: &java::util::List) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		sb.append(type_or_default_value);
		java::util::Collections::reverse(dims);
		for s in dims {
			sb.insert(0, "[");
			sb.append("; ").append(s).append("]");
		}
		java::util::Collections::reverse(dims);
		return sb.toString();
	}
	fn print_java_comment(&self, javacomment: &javaparser_core::com::github::javaparser::ast::comments::comment::Comment, arg: &java::lang::Object) {
		if javacomment != null {
			javacomment.accept(self, arg);
		}
	}
	/// /// How an item prints as a static call receiver: its D-PATH type path (`crate::p::A`),
	/// /// the same description a resolved static call gets from
	/// /// {@link TypeMapper.describe} of `resolved.declaringType()`. Null when the owner has
	/// /// nothing registered to describe (an anonymous class with no id).
	fn type_receiver(&self, owner: &crate::java2rust::rust_item::RustItem) -> java::lang::String {
		if owner == null {
			unimplemented!();
		}
		if owner.resolved != null {
			return self.transpiler.typeMapper.describe(owner.resolved);
		}
		return self.transpiler.registry.name_of(&owner.id());
	}
	/// /// Prints a non-type call scope (receiver) through its normal visitor
	/// /// path — simple names get snake_cased (`x_a_a`), `System.out`/`this.x`
	/// /// print unchanged. Type scopes (static calls) use printTypeScope instead.
	fn print_scope(&self, scope: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, arg: &java::lang::Object) {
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
	fn print_type_scope(&mut self, scope: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, arg: &java::lang::Object) {
		let full: String = self.full_dotted_name(scope);
		if full != null {
			self.printer.print(&full.substring(full.lastIndexOf('.') + 1));
		}else {scope.accept(self, arg);
		}
	}
	/// /// The full dotted name of a NameExpr / nested-FieldAccessExpr
	/// /// expression (`java.util.List`), or null if the expression is some
	/// /// other shape.
	fn full_dotted_name(&self, e: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression) -> java::lang::String {
		if e.is_name_expr() {
			return e.as_name_expr()?.get_name_as_string();
		}
		if e.is_field_access_expr() {
			let sc: Expression = e.as_field_access_expr()?.get_scope();
			if sc == null {
				return e.as_field_access_expr()?.get_name_as_string();
			}
			let prefix: String = self.full_dotted_name(sc)?;
			return if prefix == null { null } else { prefix + "." + e.as_field_access_expr()?.get_name_as_string() };
		}
		unimplemented!();
	}
	/// /// The methods this run registered that an unqualified call here could mean: every
	/// /// method named here with this many arguments, declared by the enclosing member’s type
	/// /// or one of its supertypes. javaparser’s own candidate list is walked in the JVM’s
	/// /// identity-hash order, so which entry of it a launch reaches is not a fact that
	/// /// survives two launches; this list is (see {@link propagates}, {@link report}).
	fn candidates(&self, n: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr) -> java::util::List {
		/* final */ let owner: RustItem = self.receiver_item(n);
		if owner == null {
			return ArrayList::new();
		}
		return owner.candidates(n, self.transpiler);
	}
	/// /// Which item a call's receiver belongs to: the type the call sits in when it is written
	/// /// without a scope - or through `super`, whose chain already holds the composed supertypes
	/// /// ({@link RustData.enclosingItem}) - else the item the scope's own type was registered as
	/// /// ({@link NameRegistry.item}, keyed by qualified name; {@link RustItem}). A scope whose
	/// /// type this run never declared - a JDK or dependency type - has no item: nothing here
	/// /// can out-name that call, so javaparser's answer stands.
	fn receiver_item(&self, n: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr) -> crate::java2rust::rust_item::RustItem {
		/* final */ let scope: Expression = n.get_scope().orElse(null);
		if scope == null || java::lang::instance_of::<SuperExpr>(scope) {
			return RustData::enclosing_item(n)?;
		}
		let r0 = 'try0: {
			/* final */ let r#type: ResolvedType = scope.calculate_resolved_type();
			if r#type != null && r#type.is_reference_type() {
				return self.transpiler.registry.item(&match r#type.as_reference_type() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				}.get_qualified_name());
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(_) if java::lang::instance_of::<RuntimeException>(_) || java::lang::instance_of::<StackOverflowError>(_) => {
				// The scope's type does not resolve either: nothing to out-name the call with.
				unimplemented!();
			},
			Err(_) => {
				// The scope's type does not resolve either: nothing to out-name the call with.
				unimplemented!();
			},
			Ok(_) => (),
		}
		unimplemented!();
	}
	/// /// D-DET: which error an unqualified call propagates, decided without javaparser.
	/// /// javaparser’s most-applicable pass walks an overloaded call’s candidates in
	/// /// identity-hash order, so one call site resolves to a throwing overload in one launch and
	/// /// reports ambiguity in the next — and the printed `?` moves with the answer (measured
	/// /// 2026-11-05 on an unchanged tree: `ArrayUtils.removeElement` and `addFirst` print
	/// /// `remove(array, index)?` / `insert(0, array, element)?` in some launches and bare in
	/// /// others). The call propagates when every candidate propagates — the answer any
	/// /// plausible target gives; where they disagree, no `?`. Where nothing is registered to
	/// /// decide between (a receiver this run never declared), javaparser’s answer is kept.
	fn propagates(&self, n: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr, javaparser: &java::util::Set) -> java::util::Set {
		/* final */ let targets: List = self.candidates(n);
		if targets.isEmpty() {
			return javaparser;
		}
		for target in targets {
			if target.thrown().isEmpty() {
				// A plausible target that propagates nothing: the call is not a sure `?`.
				unimplemented!();
			}
		}
		return targets.get(0).thrown();
	}
	/// /// D-T12-2: renders a single-abstract-method anonymous class as a
	/// /// closure; the SAM method's body statements become the closure body.
	fn print_anon_closure(&mut self, n: &javaparser_core::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr, arg: &java::lang::Object) {
		let m: MethodDeclaration = n.get_anonymous_class_body().get().stream().filter(|x| java::lang::instance_of::<MethodDeclaration>(x) && !md.is_static() && md.get_body().isPresent()).map(|x| x as MethodDeclaration).findFirst().orElse(null);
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
	fn stop_history_search(&self, n: &javaparser_core::com::github::javaparser::ast::node::Node) -> bool { java::lang::instance_of::<VariableDeclarator>(n) || java::lang::instance_of::<MethodCallExpr>(n) || java::lang::instance_of::<Statement>(n) || java::lang::instance_of::<ArrayAccessExpr>(n) }
}

impl RustVisitor {
	pub fn new(transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) -> crate::java2rust::rust_visitor::RustVisitor {
		let mut self_ = RustVisitor {
			base: crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter::new(),
			transpiler: null,
			printer: null,
			try_block: null,
			item: null,
			method: null,
			slice_site: false,
			is_var_decl_stmt: true,
			is_mutating: false,
			last_switch_entry: false,
			array_declaration: false,
		};

		self_.transpiler = transpiler;
		self_
	}

	fn description_of(op: &javaparser_core::com::github::javaparser::ast::expr::assign_expr::Operator) -> java::lang::String {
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

	fn description_of(op: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator) -> java::lang::String {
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

	pub fn description_of(primitive: &javaparser_core::com::github::javaparser::ast::r#type::primitive_type::Primitive) -> java::lang::String {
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

	/// /// True when the expression is a bare name resolving to an enum constant.
	fn is_enum_constant(e: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression) -> bool {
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
			Err(t) if java::lang::instance_of::<RuntimeException>(t) || java::lang::instance_of::<StackOverflowError>(t) => {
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

	/// /// Last `return` statement in a body, or null.
	fn last_return(stmts: &java::util::List) -> javaparser_core::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt {
		let mut r: ReturnStmt = null;
		for s in stmts {
			if java::lang::instance_of::<ReturnStmt>(s) {
				r = rs;
			}
		}
		return r;
	}
}

impl crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for RustVisitor {}