use crate::com::github::javaparser::ast;
use crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration;
use crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use crate::com::github::javaparser::ast::body::parameter::Parameter;
use crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration;
use crate::com::github::javaparser::ast::comments::comments_collection::CommentsCollection;
use crate::com::github::javaparser::ast::expr;
use crate::com::github::javaparser::ast::stmt::statement::Statement;
use crate::com::github::javaparser::ast::r#type;
use crate::com::github::javaparser::utils::pair::Pair;
use java::util;
use crate::com::github::javaparser::generated_java_parser_constants::GeneratedJavaParserConstants::EOF;
use crate::com::github::javaparser::ast::r#type::array_type::ArrayType::unwrapArrayTypes;
use crate::com::github::javaparser::ast::r#type::array_type::ArrayType::wrapInArrayTypes;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;

/// Base class for {@link GeneratedJavaParser}
struct GeneratedJavaParserBase {
	problems: java::util::List = ArrayList::new(),
	store_tokens: bool,
}

impl GeneratedJavaParserBase {
	/// //// Interface with the generated code
	fn get_token_source(&self) -> crate::com::github::javaparser::generated_java_parser_token_manager::GeneratedJavaParserTokenManager {}

	fn re_init(&self, provider: &crate::com::github::javaparser::provider::Provider) {}

	/* Returns the JavaParser specific token type of the last matched token */
	fn token(&self) -> crate::com::github::javaparser::java_token::JavaToken {}

	fn get_next_token(&self) -> crate::com::github::javaparser::token::Token {}

	fn get_token(&self, index: i32) -> crate::com::github::javaparser::token::Token {}

	/// ////
	/* Resets the parser for reuse, gaining a little performance */
	fn reset(&mut self, provider: &crate::com::github::javaparser::provider::Provider) {
		self.re_init(provider);
		self.problems = ArrayList::new();
		self.get_token_source().reset();
	}

	/// Return the list of JavaParser specific tokens that have been encountered while parsing code using this parser.
	/// @return a list of tokens
	pub fn get_tokens(&self) -> java::util::List {
		return self.get_token_source().get_tokens();
	}

	/* The collection of comments encountered */
	fn get_comments_collection(&self) -> crate::com::github::javaparser::ast::comments::comments_collection::CommentsCollection {
		return self.get_token_source().get_comments_collection();
	}

	/* Reports a problem to the user */
	fn add_problem(&self, message: &java::lang::String) {
		// TODO tokenRange only takes the final token. Need all the tokens.
		self.problems.add(Problem::new(message, &self.token_range(), null));
	}

	/* Returns a tokenRange that spans the last matched token */
	fn token_range(&self) -> crate::com::github::javaparser::token_range::TokenRange {
		if self.store_tokens {
			return TokenRange::new(&self.token(), &self.token());
		}
		unimplemented!();
	}

	/// Return a TokenRange spanning from begin to end
	fn range(&self, begin: &crate::com::github::javaparser::java_token::JavaToken, end: &crate::com::github::javaparser::java_token::JavaToken) -> crate::com::github::javaparser::token_range::TokenRange {
		if self.store_tokens {
			return TokenRange::new(begin, end);
		}
		unimplemented!();
	}

	/// Return a TokenRange spanning from begin to end
	fn range(&self, begin: &crate::com::github::javaparser::ast::node::Node, end: &crate::com::github::javaparser::java_token::JavaToken) -> crate::com::github::javaparser::token_range::TokenRange {
		if self.store_tokens {
			return TokenRange::new(&begin.get_token_range().get().get_begin(), end);
		}
		unimplemented!();
	}

	/// Return a TokenRange spanning from begin to end
	fn range(&self, begin: &crate::com::github::javaparser::java_token::JavaToken, end: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::token_range::TokenRange {
		if self.store_tokens {
			return TokenRange::new(begin, &end.get_token_range().get().get_end());
		}
		unimplemented!();
	}

	/// Return a TokenRange spanning from begin to end
	fn range(&self, begin: &crate::com::github::javaparser::ast::node::Node, end: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::token_range::TokenRange {
		if self.store_tokens {
			return TokenRange::new(&begin.get_token_range().get().get_begin(), &end.get_token_range().get().get_end());
		}
		unimplemented!();
	}

	/// @return secondChoice if firstChoice is JavaToken.UNKNOWN, otherwise firstChoice
	fn or_if_invalid(&self, first_choice: &crate::com::github::javaparser::java_token::JavaToken, second_choice: &crate::com::github::javaparser::java_token::JavaToken) -> crate::com::github::javaparser::java_token::JavaToken {
		if self.store_tokens {
			crate::com::github::javaparser::utils::utils::Utils::assert_not_null(first_choice)?;
			crate::com::github::javaparser::utils::utils::Utils::assert_not_null(second_choice)?;
			if first_choice.valid() || second_choice.invalid() {
				return first_choice;
			}
			return second_choice;
		}
		unimplemented!();
	}

	/// @return the begin-token secondChoice if firstChoice is JavaToken.UNKNOWN, otherwise firstChoice
	fn or_if_invalid(&self, first_choice: &crate::com::github::javaparser::java_token::JavaToken, second_choice: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::java_token::JavaToken {
		if self.store_tokens {
			return self.or_if_invalid(first_choice, &second_choice.get_token_range().get().get_begin())?;
		}
		unimplemented!();
	}

	/// Get the token that starts the NodeList l
	fn node_list_begin(&self, l: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::java_token::JavaToken {
		if !self.store_tokens || l.is_empty() {
			return crate::com::github::javaparser::java_token::INVALID;
		}
		return l.get(0).get_token_range().get().get_begin();
	}

	/* Sets the kind of the last matched token to newKind */
	fn set_token_kind(&self, new_kind: i32) {
		self.token().set_kind(new_kind);
	}

	/* Makes the parser keep a list of tokens */
	fn set_store_tokens(&mut self, store_tokens: bool) {
		self.storeTokens = store_tokens;
		self.get_token_source().set_store_tokens(store_tokens);
	}

	/* Called from within a catch block to skip forward to a known token,
	        and report the occurred exception as a problem. */
	fn recover(&self, recovery_token_type: i32, p: &crate::com::github::javaparser::parse_exception::ParseException) -> crate::com::github::javaparser::token_range::TokenRange {
		let mut begin: JavaToken = null;
		if p.currentToken != null {
			begin = self.token();
		}
		let mut t: Token;
		loop {
			t = self.get_next_token();
			if !(t.kind != recovery_token_type && t.kind != EOF) {
				break;
			}
		}
		let end: JavaToken = self.token();
		let mut token_range: TokenRange = null;
		if begin != null && end != null {
			token_range = self.range(begin, end);
		}
		self.problems.add(Problem::new(&self.make_message_for_parse_exception(p), token_range, p));
		return token_range;
	}

	/* Called from within a catch block to skip forward to a known token,
	        and report the occurred exception as a problem. */
	fn recover_statement(&self, recovery_token_type: i32, l_brace_type: i32, r_brace_type: i32, p: &crate::com::github::javaparser::parse_exception::ParseException) -> crate::com::github::javaparser::token_range::TokenRange {
		let mut begin: JavaToken = null;
		if p.currentToken != null {
			begin = self.token();
		}
		let mut level: i32 = 0;
		let mut t: Token;
		loop {
			let next_token: Token = self.get_token(1);
			if next_token != null && next_token.kind == r_brace_type && level == 0 {
				let token_range: TokenRange = self.range(begin, &self.token());
				self.problems.add(Problem::new(&self.make_message_for_parse_exception(p), token_range, p));
				return token_range;
			}
			t = self.get_next_token();
			if t.kind == l_brace_type {
				level += 1;
			} else if t.kind == r_brace_type {
				level -= 1;
			}
			if !(!(t.kind == recovery_token_type && level == 0) && t.kind != EOF) {
				break;
			}
		}
		let end: JavaToken = self.token();
		let mut token_range: TokenRange = null;
		if begin != null && end != null {
			token_range = self.range(begin, end);
		}
		self.problems.add(Problem::new(&self.make_message_for_parse_exception(p), token_range, p));
		return token_range;
	}

	/// Quickly create a new, empty, NodeList
	fn empty_node_list<T>(&self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		return NodeList::new();
	}

	/// Add obj to list and return it. Create a new list if list is null
	fn add<T>(&self, list: &mut crate::com::github::javaparser::ast::node_list::NodeList, obj: T) -> crate::com::github::javaparser::ast::node_list::NodeList {
		if list == null {
			list = NodeList::new();
		}
		list.add(obj);
		return list;
	}

	/// Add obj to list only when list is not null
	fn add_when_not_null<T>(&self, list: &crate::com::github::javaparser::ast::node_list::NodeList, obj: T) -> crate::com::github::javaparser::ast::node_list::NodeList {
		if obj == null {
			return list;
		}
		return self.add(list, obj);
	}

	/// Add obj to list at position pos
	fn prepend<T>(&self, list: &mut crate::com::github::javaparser::ast::node_list::NodeList, obj: T) -> crate::com::github::javaparser::ast::node_list::NodeList {
		if list == null {
			list = NodeList::new();
		}
		list.add_first(obj);
		return list;
	}

	/// Add obj to list
	fn add<T>(&self, list: &mut java::util::List, obj: T) -> java::util::List {
		if list == null {
			list = LinkedList::new();
		}
		list.add(obj);
		return list;
	}

	/// Propagate expansion of the range on the right to the parent. This is necessary when the right border of the child
	/// is determining the right border of the parent (i.e., the child is the last element of the parent). In this case
	/// when we "enlarge" the child we should enlarge also the parent.
	fn propagate_range_growth_on_right(&self, node: &crate::com::github::javaparser::ast::node::Node, end_node: &crate::com::github::javaparser::ast::node::Node) {
		if self.store_tokens {
			node.get_parent_node().ifPresent(|node_parent| {
				let is_child_on_the_right_border_of_parent: bool = node.get_token_range().get().get_end().equals(&node_parent.get_token_range().get().get_end());
				if is_child_on_the_right_border_of_parent {
					self.propagate_range_growth_on_right(node_parent, end_node);
				}
			});
			node.set_token_range(&self.range(node, end_node));
		}
	}

	/// Workaround for rather complex ambiguity that lambda's create
	fn generate_lambda(&self, ret: &mut crate::com::github::javaparser::ast::expr::expression::Expression, lambda_body: &crate::com::github::javaparser::ast::stmt::statement::Statement) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		if java::lang::instance_of::<EnclosedExpr>(ret) {
			let inner: Expression = (ret as EnclosedExpr).get_inner();
			let id: SimpleName = (inner as NameExpr).get_name();
			let params: NodeList<Parameter> = self.add(NodeList::new(), Parameter::new(&id.get_token_range().orElse(null), NodeList::new(), NodeList::new(), UnknownType::new(), false, NodeList::new(), id));
			ret = LambdaExpr::new(&self.range(ret, lambda_body), params, lambda_body, true);
		} else if java::lang::instance_of::<NameExpr>(ret) {
			let id: SimpleName = (ret as NameExpr).get_name();
			let params: NodeList<Parameter> = self.add(NodeList::new(), Parameter::new(&ret.get_token_range().orElse(null), NodeList::new(), NodeList::new(), UnknownType::new(), false, NodeList::new(), id));
			ret = LambdaExpr::new(&self.range(ret, lambda_body), params, lambda_body, false);
		} else if java::lang::instance_of::<LambdaExpr>(ret) {
			(ret as LambdaExpr).set_body(lambda_body)?;
			self.propagate_range_growth_on_right(ret, lambda_body);
		} else if java::lang::instance_of::<CastExpr>(ret) {
			let cast_expr: CastExpr = ret as CastExpr;
			let inner: Expression = self.generate_lambda(&cast_expr.get_expression(), lambda_body)?;
			cast_expr.set_expression(inner)?;
			self.propagate_range_growth_on_right(cast_expr, inner);
		} else {
			self.add_problem("Failed to parse lambda expression! Please create an issue at https://github.com/javaparser/javaparser/issues");
		}
		return ret;
	}

	/// Throws together an ArrayCreationExpr from a lot of pieces
	fn juggle_array_creation(&self, range: &crate::com::github::javaparser::token_range::TokenRange, level_ranges: &java::util::List, r#type: &crate::com::github::javaparser::ast::r#type::r#type::Type, dimensions: &crate::com::github::javaparser::ast::node_list::NodeList, array_annotations: &java::util::List, array_initializer_expr: &crate::com::github::javaparser::ast::expr::array_initializer_expr::ArrayInitializerExpr) -> crate::com::github::javaparser::ast::expr::array_creation_expr::ArrayCreationExpr {
		let levels: NodeList<ArrayCreationLevel> = NodeList::new();
		for i in 0..array_annotations.size() {
			levels.add(ArrayCreationLevel::new(&level_ranges.get(i), &dimensions.get(i), &array_annotations.get(i)));
		}
		return ArrayCreationExpr::new(range, r#type, levels, array_initializer_expr);
	}

	/// Throws together a Type, taking care of all the array brackets
	fn juggle_array_type(&self, partial_type: &crate::com::github::javaparser::ast::r#type::r#type::Type, additional_brackets: &java::util::List) -> crate::com::github::javaparser::ast::r#type::r#type::Type {
		let partial_parts: Pair<Type, List> = crate::com::github::javaparser::ast::r#type::array_type::ArrayType::unwrap_array_types(partial_type);
		let element_type: Type = partial_parts.a;
		let left_most_brackets: List = partial_parts.b;
		return crate::com::github::javaparser::ast::r#type::array_type::ArrayType::wrap_in_array_types(element_type, additional_brackets, left_most_brackets).clone();
	}

	/// This is the code from ParseException.initialise, modified to be more horizontal.
	fn make_message_for_parse_exception(&self, exception: &crate::com::github::javaparser::parse_exception::ParseException) -> java::lang::String {
		/* final */ let sb: StringBuilder = StringBuilder::new("Parse error. Found ");
		/* final */ let expected: StringBuilder = StringBuilder::new();
		let mut max_expected_token_sequence_length: i32 = 0;
		let sorted_options: TreeSet = TreeSet::new();
		for i in 0..exception.expectedTokenSequences.length {
			if max_expected_token_sequence_length < exception.expectedTokenSequences[i].length {
				max_expected_token_sequence_length = exception.expectedTokenSequences[i].length;
			}
			for j in 0..exception.expectedTokenSequences[i].length {
				sorted_options.add(exception.tokenImage[exception.expectedTokenSequences[i][j]]);
			}
		}
		for option in sorted_options {
			expected.append(" ").append(option);
		}
		let mut token: Token = exception.currentToken.next;
		for i in 0..max_expected_token_sequence_length {
			let token_text: String = token.image;
			let mut escaped_token_text: String = ParseException::add_escapes(token_text);
			if i != 0 {
				sb.append(" ");
			}
			if token.kind == 0 {
				sb.append(exception.tokenImage[0]);
				break;
			}
			escaped_token_text = "\"" + escaped_token_text + "\"";
			let image: String = exception.tokenImage[token.kind];
			if image.equals(escaped_token_text) {
				sb.append(image);
			} else {
				sb.append(" ").append(escaped_token_text).append(" ").append(image);
			}
			token = token.next;
		}
		if exception.expectedTokenSequences.length != 0 {
			let num_expected_tokens: i32 = exception.expectedTokenSequences.length;
			sb.append(", expected").append(if num_expected_tokens == 1 { "" } else { " one of " }).append(&expected.toString());
		}
		return sb.toString();
	}

	/// Converts a NameExpr or a FieldAccessExpr scope to a Name.
	fn scope_to_name(&self, scope: &crate::com::github::javaparser::ast::expr::expression::Expression) -> crate::com::github::javaparser::ast::expr::name::Name {
		if scope.is_name_expr() {
			let simple_name: SimpleName = scope.as_name_expr()?.get_name();
			return Name::new(&simple_name.get_token_range().orElse(null), null, &simple_name.get_identifier());
		}
		if scope.is_field_access_expr() {
			let field_access_expr: FieldAccessExpr = scope.as_field_access_expr()?;
			return Name::new(&field_access_expr.get_token_range().orElse(null), &self.scope_to_name(&field_access_expr.get_scope())?, &field_access_expr.get_name().get_identifier());
		}
		return Err(IllegalStateException::new("Unexpected expression type: " + scope.getClass().getSimpleName()));
	}

	fn unquote(&self, s: &java::lang::String) -> java::lang::String {
		return s.substring(1, s.length() - 1);
	}

	fn un_triple_quote(&self, s: &java::lang::String) -> java::lang::String {
		let mut start: i32 = 3;
		// Skip over the first end of line too:
		if s.charAt(start) == '\r' {
			start += 1;
		}
		if s.charAt(start) == '\n' {
			start += 1;
		}
		return s.substring(start, s.length() - 3);
	}

	fn set_yield_supported(&self) {
		self.get_token_source().set_yield_supported();
	}

	fn type_declarations_for_cu(&self, body_declarations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let types: NodeList<TypeDeclaration<?>> = self.empty_node_list();
		// special needs to be done. Just return the declarations cast to type declarations.
		if body_declarations.stream().allMatch(BodyDeclaration::isTypeDeclaration) {
			for body_declaration in body_declarations {
				types.add(&body_declaration.as_type_declaration()?);
			}
			return types;
		}
		// If the above return wasn't hit, then this is a compact class declaration, so the type declaration for the
		// implicit class must be created manually and all the found body declarations added as children of that.
		// We also know at this point that at least one body declaration exists, otherwise allMatch would have matched
		// the empty list.
		let compact_class: ClassOrInterfaceDeclaration = ClassOrInterfaceDeclaration::new(NodeList<Modifier>::new(), false, "$COMPACT_CLASS");
		let maybe_starting_range: Optional = body_declarations.get(0).get_token_range();
		let maybe_end_range: Optional = body_declarations.get(body_declarations.size() - 1).get_token_range();
		if maybe_starting_range.isPresent() && maybe_end_range.isPresent() {
			let begin: JavaToken = maybe_starting_range.get().get_begin();
			let end: JavaToken = maybe_end_range.get().get_end();
			let token_range: TokenRange = TokenRange::new(begin, end);
			compact_class.set_token_range(token_range);
		}
		compact_class.set_compact(true);
		compact_class.add_modifier(crate::com::github::javaparser::ast::modifier::Keyword::Final);
		for body_declaration in body_declarations {
			compact_class.add_member(body_declaration);
		}
		types.add(compact_class);
		return types;
	}
}