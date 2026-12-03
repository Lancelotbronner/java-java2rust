use crate::com::github::javaparser::generated_java_parser_constants::GeneratedJavaParserConstants::*;
use crate::com::github::javaparser::token_types::TokenTypes::eolTokenKind;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use crate::com::github::javaparser::utils::utils::Utils::decapitalize;
use java::util::Comparator::comparing;
use java::util::stream::Collectors::toList;
use crate::com::github::javaparser::java_token::JavaToken;
use crate::com::github::javaparser::range::Range;
use crate::com::github::javaparser::ast::data_key::DataKey;
use crate::com::github::javaparser::ast::modifier::Modifier;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use crate::com::github::javaparser::ast::comments;
use crate::com::github::javaparser::ast::node_types::node_with_variables::NodeWithVariables;
use crate::com::github::javaparser::ast::observer::ast_observer::AstObserver;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use crate::com::github::javaparser::ast::observer::propagating_ast_observer::PropagatingAstObserver;
use crate::com::github::javaparser::ast::r#type::primitive_type::PrimitiveType;
use crate::com::github::javaparser::ast::visitor::tree_visitor::TreeVisitor;
use crate::com::github::javaparser::printer::concrete_syntax_model::ConcreteSyntaxModel;
use crate::com::github::javaparser::printer::printer::Printer;
use crate::com::github::javaparser::printer::concretesyntaxmodel;
use crate::com::github::javaparser::printer::lexicalpreservation::lexical_difference_calculator::CsmChild;
use crate::com::github::javaparser::utils::line_separator::LineSeparator;
use crate::com::github::javaparser::utils::pair::Pair;
use java::lang::reflect::InvocationTargetException;
use java::lang::reflect::Method;
use java::lang::reflect::ParameterizedType;
use java::util;

/// The LexicalPreservingPrinter is responsible for maintaining the original formatting
/// and layout of Java source code when the Abstract Syntax Tree (AST) is modified.
/// This printer works by:
/// 1. Storing the original textual representation alongside the AST nodes
/// 2. Tracking changes made to the AST through a sophisticated change tracking system
/// 3. Applying only the necessary modifications while preserving unchanged portions
/// 4. Maintaining original spacing, comments, and formatting wherever possible
/// The lexical preservation is essential for code refactoring tools that need to
/// modify code while maintaining its original style and readability.
/// Usage Pattern:
/// 1. Setup lexical preservation on a CompilationUnit before making changes
/// 2. Modify the AST as needed
/// 3. Use this printer to generate the modified source code with preserved formatting
pub struct LexicalPreservingPrinter;

impl LexicalPreservingPrinter {
	//
	// Factory methods
	//
	/// Initializes lexical preservation for the given CompilationUnit.
	/// This method must be called before making any modifications to the AST
	/// if you want to preserve the original formatting.
	/// The setup process involves:
	/// 1. Parsing the original source code into tokens
	/// 2. Creating NodeText representations for each AST node
	/// 3. Establishing relationships between tokens and nodes
	/// 4. Setting up change observers to track future modifications
	/// @param cu The CompilationUnit to setup for lexical preservation
	/// @return The same CompilationUnit with lexical preservation enabled
	pub fn setup<N>(node: N) -> N {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(node)?;
		if crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::observer == null {
			crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::observer = crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::create_observer();
		}
		node.get_token_range().ifPresent(|r| {
			crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::store_initial_text(node);
			// Setup observer
			if !node.is_registered(crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::observer) {
				node.register_for_subtree(crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::observer)?;
			}
		});
		return node;
	}

	/*
	     * Returns true if the lexical preserving printer is initialized on the node
	     */
	pub fn is_available_on(node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		return node.contains_data(crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::NODE_TEXT_DATA);
	}

	//
	// Constructor and setup
	//
	fn create_observer() -> crate::com::github::javaparser::ast::observer::ast_observer::AstObserver {
		return Observer::new();
	}

	/// Stores the initial textual representation for all nodes in the AST.
	/// This method creates a NodeText object for each node that captures:
	/// - The original tokens associated with the node
	/// - Whitespace and formatting information
	/// - Comment associations
	/// - Token positions and relationships
	/// This initial storage is crucial for later determining what has changed
	/// and what should be preserved during printing.
	/// @param cu The root node to process
	fn store_initial_text(root: &crate::com::github::javaparser::ast::node::Node) {
		let tokens_by_node: Map = IdentityHashMap::new();
		// We go over tokens and find to which nodes they belong. Note that we do not traverse the tokens as they were
		// on a list but as they were organized in a tree. At each time we select only the branch corresponding to the
		// range of interest and ignore all other branches
		root.get_token_range().ifPresent(|root_token_range| {
			for token in root_token_range {
				let token_range: Range = token.get_range().orElseThrow(|| RuntimeException::new("Token without range: " + token));
				let owner: Node = root.find_by_range(token_range).orElseThrow(|| RuntimeException::new("Token without node owning it: " + token));
				if !tokens_by_node.containsKey(owner) {
					tokens_by_node.put(owner, LinkedList::new());
				}
				tokens_by_node.get(owner).add(token);
			}
			// Now that we know the tokens we use them to create the initial NodeText for each node
			Anon::new().visit_breadth_first(root);
		});
	}

	/// Recursively stores initial text representation for all child nodes
	/// of the given parent node.
	/// This method ensures that every node in the AST has its original
	/// textual representation captured for lexical preservation.
	/// @param node The parent node whose children should be processed
	fn store_initial_text_for_one_node(node: &crate::com::github::javaparser::ast::node::Node, node_tokens: &mut java::util::List) /* thrown(java.lang.RuntimeException) */ {
		if node_tokens == null {
			node_tokens = Collections::emptyList();
		}
		let elements: List = LinkedList::new();
		for child in node.get_child_nodes() {
			if !child.is_phantom() {
				if !child.has_range() {
					return Err(RuntimeException::new("Range not present on node " + child));
				}
				elements.add(Pair::new(&child.get_range().get(), ChildTextElement::new(child)));
			}
		}
		for token in node_tokens {
			elements.add(Pair::new(&token.get_range().get(), TokenTextElement::new(token)));
		}
		elements.sort(&java::util::Comparator::comparing(|e| e.a.begin));
		node.set_data(crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::NODE_TEXT_DATA, NodeText::new(&elements.stream().map(|p| p.b).collect(&java::util::stream::Collectors::toList())));
	}

	//
	// Iterators
	//
	fn tokens_preceeding(node: &crate::com::github::javaparser::ast::node::Node) -> java::util::Iterator {
		if !node.get_parent_node().isPresent() {
			return EmptyIterator::new();
		}
		// There is the awfully painful case of the fake types involved in variable declarators and
		// fields or variable declaration that are, of course, an exception...
		let parent_node_text: NodeText = crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::get_or_create_node_text(&node.get_parent_node().get());
		let index: i32 = parent_node_text.try_to_find_child(node);
		if index == crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText::NOT_FOUND {
			if java::lang::instance_of::<VariableDeclarator>(node.get_parent_node().get()) {
				return crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::tokens_preceeding(&node.get_parent_node().get());
			}
			return EmptyIterator<TokenTextElement>::new();
		}
		return CascadingIterator::new(&TextElementIteratorsFactory::partial_reverse_iterator(parent_node_text, index - 1), || crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::tokens_preceeding(&node.get_parent_node().get()));
	}

	//
	// Printing methods
	//
	/// Prints the given node to a string while preserving the original formatting
	/// where possible and applying changes where the AST has been modified.
	/// This method analyzes the changes made to the AST since lexical preservation
	/// was setup and generates output that:
	/// - Preserves original formatting for unchanged portions
	/// - Applies appropriate formatting for new or modified content
	/// - Maintains consistency with the original code style
	/// @param node The node to print (typically a CompilationUnit)
	/// @return A string representation of the node with preserved formatting
	pub fn print(node: &crate::com::github::javaparser::ast::node::Node) -> java::lang::String {
		let printer: Printer = DefaultLexicalPreservingPrinter::new();
		return printer.print(node);
	}

	//
	// Methods to handle transformations
	//
	fn pretty_printing_text_node(node: &crate::com::github::javaparser::ast::node::Node, node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText) /* thrown(java.lang.UnsupportedOperationException) */ {
		if java::lang::instance_of::<PrimitiveType>(node) {
			crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::interpret(node, &ConcreteSyntaxModel::for_class(&node.getClass())?, node_text)?;
			return;
		}
		if java::lang::instance_of::<TraditionalJavadocComment>(node) {
			let comment: Comment = node as TraditionalJavadocComment;
			node_text.add_token(JAVADOC_COMMENT, comment.get_header() + (node as TraditionalJavadocComment).get_content() + comment.get_footer());
			return;
		}
		if java::lang::instance_of::<BlockComment>(node) {
			let comment: Comment = node as BlockComment;
			node_text.add_token(MULTI_LINE_COMMENT, comment.get_header() + (node as BlockComment).get_content() + comment.get_footer());
			return;
		}
		if java::lang::instance_of::<LineComment>(node) {
			let comment: Comment = node as LineComment;
			node_text.add_token(SINGLE_LINE_COMMENT, comment.get_header() + comment.get_content());
			return;
		}
		if java::lang::instance_of::<Modifier>(node) {
			let modifier: Modifier = node as Modifier;
			node_text.add_token(&LexicalDifferenceCalculator::to_token(modifier)?, &modifier.get_keyword().as_string());
			return;
		}
		crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::interpret(node, &ConcreteSyntaxModel::for_class(&node.getClass())?, node_text)?;
	}

	/// TODO: Process CsmIndent and CsmUnindent before reaching this point
	fn interpret(node: &crate::com::github::javaparser::ast::node::Node, csm: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText) -> crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText {
		let calculated_syntax_model: CalculatedSyntaxModel = LexicalDifferenceCalculator::new().calculated_syntax_model_for_node(csm, node)?;
		let initial_indentation: List = crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::find_indentation(node);
		let indentation_context: IndentationContext = IndentationContext::new(initial_indentation);
		let mut pending_indentation: bool = false;
		// Add a comment and line separator if necessary
		node.get_comment().ifPresent(|comment| {
			// new comment has no range so in this case we want to force the comment before the node
			if !comment.has_range() {
				let line_separator: LineSeparator = node.get_line_ending_style_or_default(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
				calculated_syntax_model.elements.add(0, CsmToken::new(&crate::com::github::javaparser::token_types::TokenTypes::eol_token_kind(line_separator)?, &line_separator.as_raw_string()));
				calculated_syntax_model.elements.add(0, CsmChild::new(comment));
			}
		});
		for element in calculated_syntax_model.elements {
			if java::lang::instance_of::<CsmIndent>(element) {
				let index_current_element: i32 = calculated_syntax_model.elements.indexOf(element);
				if calculated_syntax_model.elements.size() > index_current_element && !(java::lang::instance_of::<CsmUnindent>(calculated_syntax_model.elements.get(index_current_element + 1))) {
					indentation_context.increase();
				}
			} else if java::lang::instance_of::<CsmUnindent>(element) {
				indentation_context.decrease();
			}
			if pending_indentation && !(java::lang::instance_of::<CsmToken>(element) && (element as CsmToken).is_new_line()) {
				indentation_context.get_current().forEach(nodeText::addElement);
			}
			pending_indentation = false;
			if java::lang::instance_of::<CsmChild>(element) {
				node_text.add_child(&(element as CsmChild).get_child());
			} else if java::lang::instance_of::<CsmToken>(element) {
				let csm_token: CsmToken = element as CsmToken;
				node_text.add_token(&csm_token.get_token_type(), &csm_token.get_content());
				if csm_token.is_new_line() {
					pending_indentation = true;
				}
			} else if java::lang::instance_of::<CsmMix>(element) {
				let csm_mix: CsmMix = element as CsmMix;
				csm_mix.get_elements().forEach(|e| crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::interpret(node, e, node_text)?);
			} else {
				// following lines
				if !(java::lang::instance_of::<CsmIndent>(element)) && !(java::lang::instance_of::<CsmUnindent>(element)) {
					return Err(UnsupportedOperationException::new("Unknown element type: " + element.getClass().getSimpleName()));
				}
			}
		}
		// so they have to be handled in a special way
		if java::lang::instance_of::<VariableDeclarator>(node) {
			let variable_declarator: VariableDeclarator = node as VariableDeclarator;
			variable_declarator.get_parent_node().ifPresent(|parent| (parent as NodeWithVariables<?>).get_maximum_common_type().ifPresent(|mct| {
				let extra_array_levels: i32 = variable_declarator.get_type().get_array_level() - mct.get_array_level();
				for i in 0..extra_array_levels {
					node_text.add_element(TokenTextElement::new(LBRACKET));
					node_text.add_element(TokenTextElement::new(RBRACKET));
				}
			}));
		}
		return node_text;
	}

	// Visible for testing
	fn get_or_create_node_text(node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText {
		if !node.contains_data(crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::NODE_TEXT_DATA) {
			let node_text: NodeText = NodeText::new();
			node.set_data(crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::NODE_TEXT_DATA, node_text);
			crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::pretty_printing_text_node(node, node_text)?;
		}
		return node.get_data(crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::NODE_TEXT_DATA)?;
	}

	// Visible for testing
	fn find_indentation(node: &crate::com::github::javaparser::ast::node::Node) -> java::util::List {
		let following_newlines: List = LinkedList::new();
		let it: Iterator = crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::tokens_preceeding(node);
		while it.hasNext() {
			let tte: TokenTextElement = it.next();
			if tte.get_token_kind() == SINGLE_LINE_COMMENT || tte.is_newline() {
				break;
			}
			following_newlines.add(tte);
		}
		Collections::reverse(following_newlines);
		for i in 0..following_newlines.size() {
			if !following_newlines.get(i).is_space_or_tab() {
				return following_newlines.subList(0, i);
			}
		}
		return following_newlines;
	}

	//
	// Helper methods
	//
	fn is_returning_optional_node_list(m: &java::lang::reflect::Method) -> bool {
		if !m.getReturnType().getCanonicalName().equals(crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::JAVA_UTIL_OPTIONAL) {
			return false;
		}
		if !(java::lang::instance_of::<ParameterizedType>(m.getGenericReturnType())) {
			return false;
		}
		let parameterized_type: ParameterizedType = m.getGenericReturnType() as ParameterizedType;
		let optional_argument: Type = parameterized_type.getActualTypeArguments()[0];
		return (optional_argument.getTypeName().startsWith(crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::JAVAPARSER_AST_NODELIST));
	}

	fn find_node_list_name(node_list: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty {
		let parent: Node = node_list.get_parent_node_for_children();
		for m in parent.getClass().getMethods() {
			if m.getParameterCount() == 0 && m.getReturnType().getCanonicalName().equals(crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::JAVAPARSER_AST_NODELIST) {
				let r0 = 'try0: {
					let raw: Object = m.invoke(parent);
					if !(java::lang::instance_of::<NodeList>(raw)) {
						break 'try0 Err(IllegalStateException::new("Expected NodeList, found " + raw.getClass().getCanonicalName()));
					}
					let result: NodeList<?> = raw as NodeList<?>;
					if result == node_list {
						let mut name: String = m.getName();
						if name.startsWith("get") {
							name = name.substring(&"get".length());
						}
						return ObservableProperty::from_camel_case_name(&crate::com::github::javaparser::utils::utils::Utils::decapitalize(name))?;
					}
					break 'try0 Ok(());
				};
				match r0 {
					Err(e) if java::lang::instance_of::<IllegalAccessException>(e) || java::lang::instance_of::<InvocationTargetException>(e) => {
						return Err(RuntimeException::new(e));
					},
					Err(_) => (),
					Ok(_) => (),
				}
			} else if m.getParameterCount() == 0 && crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::is_returning_optional_node_list(m) {
				let r0 = 'try0: {
					let raw: Optional = m.invoke(parent) as Optional;
					if raw.isPresent() && raw.get() == node_list {
						let mut name: String = m.getName();
						if name.startsWith("get") {
							name = name.substring(&"get".length());
						}
						return match ObservableProperty::from_camel_case_name(&crate::com::github::javaparser::utils::utils::Utils::decapitalize(name)) {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
					}
					break 'try0 Ok(());
				};
				match r0 {
					Err(e) if java::lang::instance_of::<IllegalAccessException>(e) || java::lang::instance_of::<InvocationTargetException>(e) => {
						break 'try0 Err(RuntimeException::new(e));
					},
					Err(_) => (),
					Ok(_) => (),
				}
			}
		}
		return Err(IllegalArgumentException::new("Cannot find list name of NodeList of size " + node_list.size()));
	}
}

static JAVA_UTIL_OPTIONAL: java::lang::String = java::lang::class_of::<Optional>().getCanonicalName();

static JAVAPARSER_AST_NODELIST: java::lang::String = java::lang::class_of::<NodeList>().getCanonicalName();

static observer: crate::com::github::javaparser::ast::observer::ast_observer::AstObserver;

pub static NODE_TEXT_DATA: crate::com::github::javaparser::ast::data_key::DataKey = Anon::new();

static LEXICAL_DIFFERENCE_CALCULATOR: crate::com::github::javaparser::printer::lexicalpreservation::lexical_difference_calculator::LexicalDifferenceCalculator = LexicalDifferenceCalculator::new();

struct Observer {
	base: crate::com::github::javaparser::ast::observer::propagating_ast_observer::PropagatingAstObserver,
}

impl Observer {
	pub fn concrete_property_change(&self, observed_node: &crate::com::github::javaparser::ast::node::Node, property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, old_value: &java::lang::Object, new_value: &java::lang::Object) /* thrown(java.lang.AssertionError | java.lang.IllegalArgumentException | java.lang.IllegalStateException | java.lang.NullPointerException | java.lang.UnsupportedOperationException) */ {
		if old_value == new_value {
			// Not really a change, ignore
			return;
		}
		if property == crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Range || property == crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::CommentedNode {
			return;
		}
		// Handle node replacements with TokenOwnerDetector
		if java::lang::instance_of::<Node>(old_value) && java::lang::instance_of::<Node>(new_value) {
			let old_node: Node = old_value as Node;
			let new_node: Node = new_value as Node;
			// Find the actual token owner
			let token_owner: Node = TokenOwnerDetector::find_token_owner(old_node)?;
			// Check if we need to regenerate the token owner instead of just the parent
			if TokenOwnerDetector::needs_regeneration(observed_node, token_owner, old_node) {
				let token_owner_text: NodeText = crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::get_or_create_node_text(token_owner)?;
				if token_owner_text != null {
					// Regenerate the token owner's NodeText instead of the observed node
					crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LEXICAL_DIFFERENCE_CALCULATOR.calculate_property_change(token_owner_text, token_owner, property, old_value, new_value)?;
					// Early exit - we've handled the change
					return;
				}
			}
		}
		if property == crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment {
			let parent_node: Optional = observed_node.get_parent_node();
			let mut node_text: NodeText = parent_node.map(|parent| crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::get_or_create_node_text(&parent_node.get())?).orElseGet(|| crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::get_or_create_node_text(observed_node)?);
			if old_value == null {
				// this case corresponds to the addition of a comment
				// Find the position of the comment node and put in front of it the [...]
				let mut index: i32 = if parent_node.isPresent() { node_text.find_child(observed_node) } else { 0 };
				/*  Add the same indentation to the comment as the previous node
	                     * for example if we want to add a comment on the body of the method declaration :
	                     * Actual code
	                     * {@code
	                     * public class Foo {
	                     *   void visit(final UnknownType n, final Void arg)
	                     *   {
	                     *   }
	                     * }
	                     * }
	                     * Expected result
	                     * {@code
	                     * public class Foo {
	                     *   void visit(final UnknownType n, final Void arg)
	                     *   //added comment <-- we should insert indentation before the comment
	                     *   {
	                     *   }
	                     * }
	                     * }
	                     */ 
				// Extract the existing indentation of the line where we'll insert the comment
				let preceding_elements: List = node_text.get_elements().subList(0, index);
				let existing_indent: List = IndentationCalculator::compute_from_preceding_elements(preceding_elements);
				// Insert the comment (WITHOUT adding indentation before, we'll add it after the EOL)
				let line_separator: LineSeparator = observed_node.get_line_ending_style_or_default(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
				for element in self.make_comment_tokens(new_value as Comment)? {
					node_text.add_element({ let index_ = index; index += 1; index_ }, element);
				}
				// Insert EOL
				node_text.add_token(index, &crate::com::github::javaparser::token_types::TokenTypes::eol_token_kind(line_separator)?, &line_separator.as_raw_string());
				index += 1;
				// Restore the indentation for the node that follows
				for indent_element in existing_indent {
					if java::lang::instance_of::<TokenTextElement>(indent_element) {
						let token_element: TokenTextElement = indent_element as TokenTextElement;
						node_text.add_element({ let index_ = index; index += 1; index_ }, TokenTextElement::new(&token_element.get_token_kind(), &token_element.get_text()));
					}
				}
			} else if new_value == null {
				// this case corresponds to a deletion of a comment
				if java::lang::instance_of::<Comment>(old_value) {
					if (old_value as Comment).is_orphan() {
						node_text = crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::get_or_create_node_text(observed_node)?;
					}
					let index_and_count: Pair<Integer, Integer> = self.get_index_and_count_of_comment_tokens(old_value as Comment, node_text);
					let index: i32 = index_and_count.a;
					for i in 0..index_and_count.b {
						node_text.remove_element(index);
					}
					if self.is_complete_line(&node_text.get_elements(), index) {
						self.remove_all_extra_characters(&node_text.get_elements(), index);
					} else {
						self.remove_all_extra_characters_starting_from(&node_text.get_elements().listIterator(index));
					}
				} else {
					return Err(UnsupportedOperationException::new("Trying to remove something that is not a comment!"));
				}
			} else {
				// this is a replacement of a comment
				let matching_tokens: List = self.find_token_text_element_for_comment(old_value as Comment, node_text);
				if (java::lang::instance_of::<MarkdownComment>(old_value) && matching_tokens.isEmpty()) || (!(java::lang::instance_of::<MarkdownComment>(old_value)) && matching_tokens.size() != 1) {
					return Err(IllegalStateException::new("The matching comment to be replaced could not be found"));
				}
				let new_comment: Comment = new_value as Comment;
				let first_matching_element: TokenTextElement = matching_tokens.get(0);
				let mut index: i32 = node_text.find_element(&first_matching_element.and(&first_matching_element.match_by_range()));
				// When replacing a MarkdownComment, all matching tokens must be removed before adding new ones
				for i in 0..matching_tokens.size() {
					node_text.remove_element(index);
				}
				for new_element in self.make_comment_tokens(new_comment)? {
					node_text.add_element({ let index_ = index; index += 1; index_ }, new_element);
				}
			}
		}
		let mut node_text: NodeText = crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::get_or_create_node_text(observed_node)?;
		if node_text == null {
			return Err(NullPointerException::new(&observed_node.getClass().getSimpleName()));
		}
		crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LEXICAL_DIFFERENCE_CALCULATOR.calculate_property_change(node_text, observed_node, property, old_value, new_value)?;
	}

	fn is_complete_line(&self, elements: &java::util::List, index: i32) -> bool {
		if index <= 0 || index >= elements.size() {
			return false;
		}
		let mut is_complete_line: bool = true;
		let mut iterator: ListIterator = elements.listIterator(index);
		// verify if elements after the index are only spaces or tabs
		while iterator.hasNext() {
			let text_element: TextElement = iterator.next();
			if text_element.is_newline() {
				break;
			}
			if text_element.is_space_or_tab() {
				continue;
			}
			is_complete_line = false;
			break;
		}
		// verify if elements before the index are only spaces or tabs
		iterator = elements.listIterator(index);
		while iterator.hasPrevious() && is_complete_line {
			let text_element: TextElement = iterator.previous();
			if text_element.is_newline() {
				break;
			}
			if text_element.is_space_or_tab() {
				continue;
			}
			is_complete_line = false;
		}
		return is_complete_line;
	}

	fn remove_all_extra_characters(&self, elements: &java::util::List, index: i32) {
		if index < 0 || index >= elements.size() {
			return;
		}
		self.remove_all_extra_characters_starting_from(&elements.listIterator(index));
		self.remove_all_extra_characters_before_position(&elements.listIterator(index));
	}

	/*
	         * Removes all spaces,tabs characters before this position
	         */
	fn remove_all_extra_characters_before_position(&self, iterator: &java::util::ListIterator) {
		while iterator.hasPrevious() {
			let text_element: TextElement = iterator.previous();
			if text_element.is_space_or_tab() {
				iterator.remove();
				continue;
			}
			break;
		}
	}

	/*
	         * Removes all spaces,tabs or new line characters starting from this position
	         */
	fn remove_all_extra_characters_starting_from(&self, iterator: &java::util::ListIterator) {
		while iterator.hasNext() {
			let text_element: TextElement = iterator.next();
			if text_element.is_space_or_tab() {
				iterator.remove();
				continue;
			}
			if text_element.is_newline() {
				iterator.remove();
			}
			break;
		}
	}

	/// Comments must be converted to TokenTextElements that the LPP can work with. For the other comments this is
	/// simple since there is a TokenType corresponding to them. A TokenTextElement can just be created from the
	/// header, footer, and content of the comment. This is not the case for MarkdownComments, however, since a
	/// MarkdownComment is made up of a sequence of whitespace and line comment tokens. This sequence is therefore
	/// manually reconstructed from the comment content.
	fn convert_markdown_comment_content_to_tokens(&self, comment: &crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment) -> java::util::List {
		let tokens: ArrayList = ArrayList::new();
		let content: String = comment.get_content();
		for i in 0..content.length() {
			if content.charAt(i) == '/' {
				let comment_start: i32 = i;
				while i < content.length() - 1 {
					if content.charAt(i + 1) == '\n' || content.charAt(i + 1) == '\r' {
						break;
					}
					i += 1;
				}
				tokens.add(TokenTextElement::new(SINGLE_LINE_COMMENT, &content.substring(comment_start, i + 1)));
			} else if content.charAt(i) == '\r' {
				if i < content.length() - 1 && content.charAt(i + 1) == '\n' {
					tokens.add(TokenTextElement::new(SPACE, "\r\n"));
					i += 1;
				} else {
					tokens.add(TokenTextElement::new(SPACE, "\r"));
				}
			} else if Character::isWhitespace(&content.charAt(i)) {
				tokens.add(TokenTextElement::new(SPACE, &Character::toString(&content.charAt(i))));
			} else {
				return Err(IllegalArgumentException::new("Expected Markdown comment content format, but got " + comment));
			}
		}
		return tokens;
	}

	fn make_comment_tokens(&self, new_comment: &crate::com::github::javaparser::ast::comments::comment::Comment) -> java::util::List {
		let tokens: List = ArrayList::new();
		if new_comment.is_javadoc_comment() {
			let t: TokenTextElement = TokenTextElement::new(JAVADOC_COMMENT, new_comment.get_header() + new_comment.get_content() + new_comment.get_footer());
			tokens.add(t);
		} else if new_comment.is_line_comment() {
			let t: TokenTextElement = TokenTextElement::new(SINGLE_LINE_COMMENT, new_comment.get_header() + new_comment.get_content());
			tokens.add(t);
		} else if new_comment.is_block_comment() {
			let t: TokenTextElement = TokenTextElement::new(MULTI_LINE_COMMENT, new_comment.get_header() + new_comment.get_content() + new_comment.get_footer());
			tokens.add(t);
		} else if new_comment.is_markdown_comment() {
			tokens.addAll(&self.convert_markdown_comment_content_to_tokens(&new_comment.as_markdown_comment()?)?);
		} else {
			return Err(UnsupportedOperationException::new("Unknown type of comment: " + new_comment.getClass().getSimpleName()));
		}
		return tokens;
	}

	fn get_index_and_count_of_comment_tokens(&self, old_value: &crate::com::github::javaparser::ast::comments::comment::Comment, node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText) -> crate::com::github::javaparser::utils::pair::Pair {
		let matching_tokens: List = self.find_token_text_element_for_comment(old_value, node_text);
		if !matching_tokens.isEmpty() {
			let matching_element: TextElement = matching_tokens.get(0);
			return Pair::new(&node_text.find_element(&matching_element.and(&matching_element.match_by_range())), &matching_tokens.size());
		}
		// If no matching TokenTextElements were found, we try searching through ChildTextElements as well
		let matching_childs: List = self.find_child_text_element_for_comment(old_value, node_text)?;
		let matching_child: ChildTextElement = matching_childs.get(0);
		return Pair::new(&node_text.find_element(&matching_child.and(&matching_child.match_by_range())), &matching_childs.size());
	}

	/*
	         * Comment
	         */
	fn find_child_text_element_for_comment(&self, old_value: &crate::com::github::javaparser::ast::comments::comment::Comment, node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText) -> java::util::List {
		let mut matching_child_elements: List;
		matching_child_elements = self.select_matching_child_elements(old_value, node_text);
		if matching_child_elements.size() > 1 {
			// Duplicate child nodes found, refine the result
			matching_child_elements = matching_child_elements.stream().filter(|t| t.get_child().has_range() && old_value.has_range()).filter(|t| t.get_child().get_range().get().equals(&old_value.get_range().get()) || (t.get_child().get_comment().isPresent() && t.get_child().get_comment().get().has_range() && t.get_child().get_comment().get().get_range().get().equals(&old_value.get_range().get()))).collect(&java::util::stream::Collectors::toList());
		}
		if matching_child_elements.size() != 1 {
			return Err(IllegalStateException::new("The matching child text element for the comment to be removed could not be found."));
		}
		return matching_child_elements;
	}

	fn select_matching_child_elements(&self, old_value: &crate::com::github::javaparser::ast::comments::comment::Comment, node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText) -> java::util::List {
		let result: List = ArrayList::new();
		let child_text_elements: List = node_text.get_elements().stream().filter(|e| e.is_child()).map(|c| c as ChildTextElement).collect(&java::util::stream::Collectors::toList());
		let iterator: ListIterator = child_text_elements.listIterator();
		while iterator.hasNext() {
			let text_element: ChildTextElement = iterator.next();
			if text_element.is_comment() && self.is_same_comment((text_element.get_child() as Comment), old_value) {
				result.add(text_element);
				continue;
			}
			let node: Node = text_element.get_child();
			if node.get_comment().isPresent() && self.is_same_comment(&node.get_comment().get(), old_value) {
				result.add(text_element);
				continue;
			}
		}
		return result;
	}

	fn is_same_comment(&self, child_value: &crate::com::github::javaparser::ast::comments::comment::Comment, old_value: &crate::com::github::javaparser::ast::comments::comment::Comment) -> bool {
		return child_value.get_content().equals(&old_value.get_content());
	}

	fn find_token_text_element_for_comment(&self, old_value: &crate::com::github::javaparser::ast::comments::comment::Comment, node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText) -> java::util::List {
		let mut matching_tokens: List;
		if java::lang::instance_of::<TraditionalJavadocComment>(old_value) {
			matching_tokens = node_text.get_elements().stream().filter(|e| e.is_token(JAVADOC_COMMENT)).map(|e| e as TokenTextElement).filter(|t| t.get_text().equals(&old_value.as_string())).collect(&java::util::stream::Collectors::toList());
		} else if java::lang::instance_of::<BlockComment>(old_value) {
			matching_tokens = node_text.get_elements().stream().filter(|e| e.is_token(MULTI_LINE_COMMENT)).map(|e| e as TokenTextElement).filter(|t| t.get_text().equals(&old_value.as_string())).collect(&java::util::stream::Collectors::toList());
		} else if java::lang::instance_of::<MarkdownComment>(old_value) {
			// Because a MarkdownComment consists of a sequence of tokens (as opposed to the other comment types
			// which consist of a single token), all the tokens making up the MarkdownComment need to be found to
			// be able to correctly replace or delete it.
			matching_tokens = ArrayList::new();
			let maybe_matching_tokens: ArrayList = ArrayList::new();
			let mut in_match: bool = false;
			let old_content: String = old_value.as_markdown_comment()?.get_content();
			let text_elements: List = node_text.get_elements();
			for text_element in text_elements {
				if in_match {
					// If a matching start has been found, then add all following tokens to maybeMatchingTokens
					// until either a matching end is found, at which point the token range is added to
					// matchingTokens, or a non-whitespace, non-comment token is found at which point we know the
					// maybeMatchingTokens do not actually match the markdown comment (just some prefix of it), so
					// maybeMatchingTokens is cleared.
					maybe_matching_tokens.add(text_element);
					if text_element.is_token(SINGLE_LINE_COMMENT) && old_content.endsWith(&text_element.expand()) {
						// We have a matching start and end, so check that the full text matches.
						let sb: StringBuilder = StringBuilder::new();
						for elem in maybe_matching_tokens {
							sb.append(&(elem as TokenTextElement).get_text());
						}
						if sb.toString().equals(old_content) {
							matching_tokens.addAll(&maybe_matching_tokens.stream().map(|e| e as TokenTextElement).collect(&java::util::stream::Collectors::toList()));
							// Clear and continue, since multiple markdown comments may have the same content
							maybe_matching_tokens.clear();
							in_match = false;
						} else {
							maybe_matching_tokens.clear();
							in_match = false;
						}
					}
				} else if text_element.is_token(SINGLE_LINE_COMMENT) && old_content.startsWith(&(text_element as TokenTextElement).get_text()) {
					// Found a line comment that matches the first line of the markdown comment, so start looking
					// for the rest of the comment.
					maybe_matching_tokens.add(text_element);
					in_match = true;
				}
			}
		} else {
			matching_tokens = node_text.get_elements().stream().filter(|e| e.is_token(SINGLE_LINE_COMMENT)).map(|e| e as TokenTextElement).filter(|t| t.get_text().trim().equals(&(old_value.as_string()).trim())).collect(&java::util::stream::Collectors::toList());
		}
		// as comments with the same content may exist on different lines.
		return matching_tokens.stream().filter(|t| (!t.get_token().has_range() && !old_value.has_range()) || (t.get_token().has_range() && old_value.has_range() && old_value.get_range().get().contains(&t.get_token().get_range().get()))).collect(&java::util::stream::Collectors::toList());
	}

	/// This method inserts new space tokens at the given {@code index}. If a new
	/// comment is added to the token list at the position following {@code index},
	/// the new comment and the node will have the same indent.
	/// @param nodeText The text of the node
	/// @param index    The position at which the analysis should start
	fn fix_indent_of_added_node(&self, node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText, index: i32) {
		if index <= 0 {
			return;
		}
		// finds the existing indentation
		let existing_indent: List = IndentationCalculator::compute_from_preceding_elements(&node_text.get_elements().subList(0, index + 1));
		if existing_indent.isEmpty() {
			return;
		}
		// Find the last newline before index
		let mut last_newline_index: i32 = -1;
		{
			let mut i: i32 = index;
			while i >= 0 {
				if node_text.get_text_element(i).is_newline() {
					last_newline_index = i;
					break;
				}
				i -= 1;
			}
		}
		// If there is no newline or if the newline is just before the index, do nothing.
		if last_newline_index == -1 || last_newline_index == index - 1 {
			return;
		}
		// The indentation elements are inserted at the given index.
		for indent_element in existing_indent {
			if java::lang::instance_of::<TokenTextElement>(indent_element) {
				let token_element: TokenTextElement = indent_element as TokenTextElement;
				node_text.add_element(index, TokenTextElement::new(&token_element.get_token_kind(), &token_element.get_text()));
			}
		}
	}

	pub fn concrete_list_change(&self, changed_list: &crate::com::github::javaparser::ast::node_list::NodeList, r#type: &crate::com::github::javaparser::ast::observer::ast_observer::ListChangeType, index: i32, node_added_or_removed: &crate::com::github::javaparser::ast::node::Node) /* thrown(java.lang.IllegalArgumentException | java.lang.IllegalStateException | java.lang.RuntimeException | java.lang.UnsupportedOperationException) */ {
		let node_text: NodeText = crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::get_or_create_node_text(&changed_list.get_parent_node_for_children())?;
		/* final */ let mut difference_elements: List;
		if r#type == crate::com::github::javaparser::ast::observer::ast_observer::ListChangeType::Removal {
			difference_elements = crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LEXICAL_DIFFERENCE_CALCULATOR.calculate_list_removal_difference(&crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::find_node_list_name(changed_list)?, changed_list, index)?;
		} else if r#type == crate::com::github::javaparser::ast::observer::ast_observer::ListChangeType::Addition {
			difference_elements = crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LEXICAL_DIFFERENCE_CALCULATOR.calculate_list_addition_difference(&crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::find_node_list_name(changed_list)?, changed_list, index, node_added_or_removed)?;
		} else {
			return Err(UnsupportedOperationException::new("Unknown change type: " + r#type));
		}
		let difference: Difference = Difference::new(difference_elements, node_text, &changed_list.get_parent_node_for_children());
		difference.apply()?;
	}

	pub fn concrete_list_replacement(&self, changed_list: &crate::com::github::javaparser::ast::node_list::NodeList, index: i32, old_value: &crate::com::github::javaparser::ast::node::Node, new_value: &crate::com::github::javaparser::ast::node::Node) /* thrown(java.lang.IllegalArgumentException | java.lang.IllegalStateException | java.lang.RuntimeException | java.lang.UnsupportedOperationException) */ {
		let node_text: NodeText = crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::get_or_create_node_text(&changed_list.get_parent_node_for_children())?;
		let difference_elements: List = crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LEXICAL_DIFFERENCE_CALCULATOR.calculate_list_replacement_difference(&crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::find_node_list_name(changed_list)?, changed_list, index, new_value)?;
		let difference: Difference = Difference::new(difference_elements, node_text, &changed_list.get_parent_node_for_children());
		difference.apply()?;
	}
}

impl crate::com::github::javaparser::ast::observer::ast_observer::AstObserver for Observer {}

struct Anon;

impl Anon {
	pub fn process(&self, node: &crate::com::github::javaparser::ast::node::Node) /* thrown(java.lang.RuntimeException) */ {
		if !node.is_phantom() {
			crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter::store_initial_text_for_one_node(node, &tokens_by_node.get(node))?;
		}
	}
}