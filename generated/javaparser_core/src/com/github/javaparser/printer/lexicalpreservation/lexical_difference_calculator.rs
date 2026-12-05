use crate::com::github::javaparser::printer::lexicalpreservation::*;
use java::lang::*;
use crate::com::github::javaparser::generated_java_parser_constants::GeneratedJavaParserConstants;
use crate::com::github::javaparser::ast::modifier::Modifier;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::expr::char_literal_expr::CharLiteralExpr;
use crate::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr;
use crate::com::github::javaparser::ast::expr::string_literal_expr::StringLiteralExpr;
use crate::com::github::javaparser::ast::expr::text_block_literal_expr::TextBlockLiteralExpr;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use crate::com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt;
use crate::com::github::javaparser::printer::concrete_syntax_model::ConcreteSyntaxModel;
use crate::com::github::javaparser::printer::source_printer::SourcePrinter;
use crate::com::github::javaparser::printer::stringable::Stringable;
use crate::com::github::javaparser::printer::concretesyntaxmodel::*;
use crate::com::github::javaparser::printer::lexicalpreservation::changes::*;
use crate::com::github::javaparser::utils::line_separator::LineSeparator;
use java::util::*;

struct LexicalDifferenceCalculator;

impl LexicalDifferenceCalculator {
	fn calculate_list_removal_difference(&self, observable_property: &ObservableProperty, node_list: &NodeList, index: i32) -> List {
		let container: Node = node_list.get_parent_node_for_children();
		let element: CsmElement = ConcreteSyntaxModel::for_class(&container.getClass())?;
		let original: CalculatedSyntaxModel = self.calculated_syntax_model_for_node(element, container);
		let after: CalculatedSyntaxModel = self.calculated_syntax_model_after_list_removal(element, observable_property, node_list, index);
		return DifferenceElementCalculator::new().calculate(original, after);
	}

	fn calculate_list_addition_difference(&self, observable_property: &ObservableProperty, node_list: &NodeList, index: i32, node_added: &Node) -> List {
		let container: Node = node_list.get_parent_node_for_children();
		let element: CsmElement = ConcreteSyntaxModel::for_class(&container.getClass())?;
		let original: CalculatedSyntaxModel = self.calculated_syntax_model_for_node(element, container);
		let after: CalculatedSyntaxModel = self.calculated_syntax_model_after_list_addition(element, observable_property, node_list, index, node_added);
		let difference_elements: List = DifferenceElementCalculator::new().calculate(original, after);
		// Set the line separator character tokens
		let line_separator: LineSeparator = container.get_line_ending_style_or_default(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
		self.replace_eol_tokens(difference_elements, line_separator);
		return difference_elements;
	}

	/*
	     * Replace EOL token in the list of {@code DifferenceElement} by the specified line separator
	     */
	fn replace_eol_tokens(&self, difference_elements: &List, line_separator: &LineSeparator) {
		let eol: CsmElement = self.get_new_line_token(line_separator);
		for i in 0..difference_elements.size() {
			let difference_element: DifferenceElement = difference_elements.get(i);
			difference_elements.set(i, &difference_element.replace_eol_tokens(eol));
		}
	}

	/*
	     * Returns a new line token
	     */
	fn get_new_line_token(&self, line_separator: &LineSeparator) -> CsmElement {
		return CsmElement::newline(line_separator)?;
	}

	fn calculate_list_replacement_difference(&self, observable_property: &ObservableProperty, node_list: &NodeList, index: i32, new_value: &Node) -> List {
		let container: Node = node_list.get_parent_node_for_children();
		let element: CsmElement = ConcreteSyntaxModel::for_class(&container.getClass())?;
		let original: CalculatedSyntaxModel = self.calculated_syntax_model_for_node(element, container);
		let after: CalculatedSyntaxModel = self.calculated_syntax_model_after_list_replacement(element, observable_property, node_list, index, new_value);
		return DifferenceElementCalculator::new().calculate(original, after);
	}

	fn calculate_property_change(&self, node_text: &NodeText, observed_node: &Node, property: &ObservableProperty, old_value: &Object, new_value: &Object) /* thrown(java.lang.NullPointerException | java.lang.UnsupportedOperationException) */ {
		if node_text == null {
			return Err(NullPointerException::new());
		}
		let element: CsmElement = ConcreteSyntaxModel::for_class(&observed_node.getClass())?;
		let original: CalculatedSyntaxModel = self.calculated_syntax_model_for_node(element, observed_node);
		let after: CalculatedSyntaxModel = self.calculated_syntax_model_after_property_change(element, observed_node, property, old_value, new_value);
		let difference_elements: List = DifferenceElementCalculator::new().calculate(original, after);
		let difference: Difference = Difference::new(difference_elements, node_text, observed_node);
		difference.apply()?;
	}

	// Visible for testing
	fn calculated_syntax_model_for_node(&self, csm: &CsmElement, node: &Node) -> CalculatedSyntaxModel {
		let elements: List = LinkedList::new();
		self.calculated_syntax_model_for_node(csm, node, elements, NoChange::new())?;
		return CalculatedSyntaxModel::new(elements);
	}

	fn calculated_syntax_model_for_node(&self, node: &Node) -> CalculatedSyntaxModel {
		return self.calculated_syntax_model_for_node(&ConcreteSyntaxModel::for_class(&node.getClass())?, node)?;
	}

	fn calculated_syntax_model_for_node(&self, csm: &CsmElement, node: &Node, elements: &List, change: &Change) /* thrown(java.lang.IllegalStateException | java.lang.RuntimeException | java.lang.UnsupportedOperationException) */ {
		if java::lang::instance_of::<CsmSequence>(csm) {
			let csm_sequence: CsmSequence = csm as CsmSequence;
			csm_sequence.get_elements().forEach(|e| self.calculated_syntax_model_for_node(e, node, elements, change)?);
		} else if java::lang::instance_of::<CsmComment>(csm) {// nothing to do
		} else if java::lang::instance_of::<CsmSingleReference>(csm) {
			let csm_single_reference: CsmSingleReference = csm as CsmSingleReference;
			let mut child: Node;
			if java::lang::instance_of::<PropertyChange>(change) && (change as PropertyChange).get_property() == csm_single_reference.get_property() {
				child = (change as PropertyChange).get_new_value() as Node;
				if java::lang::instance_of::<LambdaExpr>(node) && java::lang::instance_of::<ExpressionStmt>(child) {
					// Same edge-case as in DefaultPrettyPrinterVisitor.visit(LambdaExpr, Void)
					child = (child as ExpressionStmt).get_expression();
				}
			} else {
				child = csm_single_reference.get_property().get_value_as_single_reference(node)?;
			}
			if child != null {
				elements.add(CsmChild::new(child));
			}
		} else if java::lang::instance_of::<CsmNone>(csm) {// nothing to do
		} else if java::lang::instance_of::<CsmToken>(csm) {
			elements.add(csm);
		} else if java::lang::instance_of::<CsmOrphanCommentsEnding>(csm) {// nothing to do
		} else if java::lang::instance_of::<CsmList>(csm) {
			let csm_list: CsmList = csm as CsmList;
			if csm_list.get_property().is_about_nodes() {
				let raw_value: Object = change.get_value(&csm_list.get_property(), node);
				let mut node_list: NodeList<?>;
				if java::lang::instance_of::<Optional>(raw_value) {
					let optional: Optional = raw_value as Optional;
					if optional.isPresent() {
						if !(java::lang::instance_of::<NodeList>(optional.get())) {
							return Err(IllegalStateException::new("Expected NodeList, found " + optional.get().getClass().getCanonicalName()));
						}
						node_list = optional.get() as NodeList<?>;
					} else {
						node_list = NodeList::new();
					}
				} else {
					if !(java::lang::instance_of::<NodeList>(raw_value)) {
						return Err(IllegalStateException::new("Expected NodeList, found " + raw_value.getClass().getCanonicalName()));
					}
					node_list = raw_value as NodeList<?>;
				}
				if !node_list.is_empty() {
					self.calculated_syntax_model_for_node(&csm_list.get_preceeding(), node, elements, change)?;
					for i in 0..node_list.size() {
						if i != 0 {
							self.calculated_syntax_model_for_node(&csm_list.get_separator_pre(), node, elements, change)?;
						}
						elements.add(CsmChild::new(&node_list.get(i)));
						if i != (node_list.size() - 1) {
							self.calculated_syntax_model_for_node(&csm_list.get_separator_post(), node, elements, change)?;
						}
					}
					self.calculated_syntax_model_for_node(&csm_list.get_following(), node, elements, change)?;
				}
			} else {
				let collection: Collection = change.get_value(&csm_list.get_property(), node) as Collection;
				if !collection.isEmpty() {
					self.calculated_syntax_model_for_node(&csm_list.get_preceeding(), node, elements, change)?;
					let mut first: bool = true;
					{
						let mut it: Iterator = collection.iterator();
						while it.hasNext() {
							if !first {
								self.calculated_syntax_model_for_node(&csm_list.get_separator_pre(), node, elements, change)?;
							}
							let value: Object = it.next();
							if java::lang::instance_of::<Modifier>(value) {
								let modifier: Modifier = value as Modifier;
								elements.add(CsmToken::new(&LexicalDifferenceCalculator::to_token(modifier)?));
							} else {
								return Err(UnsupportedOperationException::new("Not supported value found: " + it.next().getClass().getSimpleName()));
							}
							if it.hasNext() {
								self.calculated_syntax_model_for_node(&csm_list.get_separator_post(), node, elements, change)?;
							}
							first = false;
						}
					}
					self.calculated_syntax_model_for_node(&csm_list.get_following(), node, elements, change)?;
				}
			}
		} else if java::lang::instance_of::<CsmConditional>(csm) {
			let csm_conditional: CsmConditional = csm as CsmConditional;
			let satisfied: bool = change.evaluate(csm_conditional, node)?;
			if satisfied {
				self.calculated_syntax_model_for_node(&csm_conditional.get_then_element(), node, elements, change)?;
			} else {
				self.calculated_syntax_model_for_node(&csm_conditional.get_else_element(), node, elements, change)?;
			}
		} else if java::lang::instance_of::<CsmIndent>(csm) {
			elements.add(csm);
		} else if java::lang::instance_of::<CsmUnindent>(csm) {
			elements.add(csm);
		} else if java::lang::instance_of::<CsmAttribute>(csm) {
			let csm_attribute: CsmAttribute = csm as CsmAttribute;
			let value: Object = change.get_value(&csm_attribute.get_property(), node);
			let mut text: String = value.toString();
			if java::lang::instance_of::<Stringable>(value) {
				text = (value as Stringable).as_string();
			}
			elements.add(CsmToken::new(&csm_attribute.get_token_type(node, &value.toString(), text)?, text));
		} else if (java::lang::instance_of::<CsmString>(csm)) && (java::lang::instance_of::<StringLiteralExpr>(node)) {
			// contain the new value, otherwise the original/current value should be used.
			if java::lang::instance_of::<PropertyChange>(change) {
				elements.add(CsmToken::new(GeneratedJavaParserConstants.STRING_LITERAL, "\"" + (change as PropertyChange).get_new_value() + "\""));
			} else {
				elements.add(CsmToken::new(GeneratedJavaParserConstants.STRING_LITERAL, "\"" + (node as StringLiteralExpr).get_value() + "\""));
			}
		} else if (java::lang::instance_of::<CsmString>(csm)) && (java::lang::instance_of::<TextBlockLiteralExpr>(node)) {
			// Per https://openjdk.java.net/jeps/378#1--Line-terminators, any 'CRLF' and 'CR' are turned into 'LF'
			// before interpreting the text
			let eol: String = node.get_line_ending_style()?.to_string();
			// FIXME: csm should be CsmTextBlock -- See also #2677
			if java::lang::instance_of::<PropertyChange>(change) {
				elements.add(CsmToken::new(GeneratedJavaParserConstants.TEXT_BLOCK_LITERAL, "\"\"\"" + eol + (change as PropertyChange).get_new_value() + "\"\"\""));
			} else {
				elements.add(CsmToken::new(GeneratedJavaParserConstants.TEXT_BLOCK_LITERAL, "\"\"\"" + eol + (node as TextBlockLiteralExpr).get_value() + "\"\"\""));
			}
		} else if (java::lang::instance_of::<CsmChar>(csm)) && (java::lang::instance_of::<CharLiteralExpr>(node)) {
			if java::lang::instance_of::<PropertyChange>(change) {
				elements.add(CsmToken::new(GeneratedJavaParserConstants.CHAR, "'" + (change as PropertyChange).get_new_value() + "'"));
			} else {
				elements.add(CsmToken::new(GeneratedJavaParserConstants.CHAR, "'" + (node as CharLiteralExpr).get_value() + "'"));
			}
		} else if java::lang::instance_of::<CsmMix>(csm) {
			let csm_mix: CsmMix = csm as CsmMix;
			let mix_elements: List = LinkedList::new();
			csm_mix.get_elements().forEach(|e| self.calculated_syntax_model_for_node(e, node, mix_elements, change)?);
			elements.add(CsmMix::new(mix_elements));
		} else if java::lang::instance_of::<CsmChild>(csm) {
			elements.add(csm);
		} else {
			return Err(UnsupportedOperationException::new("Not supported element type: " + csm.getClass().getSimpleName() + " " + csm));
		}
	}

	pub fn to_token(modifier: &Modifier) -> i32 {
		match modifier.get_keyword() {
			Keyword::Public => GeneratedJavaParserConstants.PUBLIC,
			Keyword::Private => GeneratedJavaParserConstants.PRIVATE,
			Keyword::Protected => GeneratedJavaParserConstants.PROTECTED,
			Keyword::Static => GeneratedJavaParserConstants.STATIC,
			Keyword::Final => GeneratedJavaParserConstants.FINAL,
			Keyword::Abstract => GeneratedJavaParserConstants.ABSTRACT,
			Keyword::Transient => GeneratedJavaParserConstants.TRANSIENT,
			Keyword::Synchronized => GeneratedJavaParserConstants.SYNCHRONIZED,
			Keyword::Volatile => GeneratedJavaParserConstants.VOLATILE,
			Keyword::Native => GeneratedJavaParserConstants.NATIVE,
			Keyword::Strictfp => GeneratedJavaParserConstants.STRICTFP,
			Keyword::Transitive => GeneratedJavaParserConstants.TRANSITIVE,
			_ => {
				return Err(UnsupportedOperationException::new("Not supported keyword" + modifier.get_keyword().name()));
			}
		}
	}

	// /
	// / Methods that calculate CalculatedSyntaxModel
	// /
	// Visible for testing
	fn calculated_syntax_model_after_property_change(&self, node: &Node, property: &ObservableProperty, old_value: &Object, new_value: &Object) -> CalculatedSyntaxModel {
		return self.calculated_syntax_model_after_property_change(&ConcreteSyntaxModel::for_class(&node.getClass())?, node, property, old_value, new_value);
	}

	// Visible for testing
	fn calculated_syntax_model_after_property_change(&self, csm: &CsmElement, node: &Node, property: &ObservableProperty, old_value: &Object, new_value: &Object) -> CalculatedSyntaxModel {
		let elements: List = LinkedList::new();
		self.calculated_syntax_model_for_node(csm, node, elements, PropertyChange::new(property, old_value, new_value))?;
		return CalculatedSyntaxModel::new(elements);
	}

	// Visible for testing
	fn calculated_syntax_model_after_list_removal(&self, csm: &CsmElement, observable_property: &ObservableProperty, node_list: &NodeList, index: i32) -> CalculatedSyntaxModel {
		let elements: List = LinkedList::new();
		let container: Node = node_list.get_parent_node_for_children();
		self.calculated_syntax_model_for_node(csm, container, elements, ListRemovalChange::new(observable_property, index))?;
		return CalculatedSyntaxModel::new(elements);
	}

	// Visible for testing
	fn calculated_syntax_model_after_list_addition(&self, csm: &CsmElement, observable_property: &ObservableProperty, node_list: &NodeList, index: i32, node_added: &Node) -> CalculatedSyntaxModel {
		let elements: List = LinkedList::new();
		let container: Node = node_list.get_parent_node_for_children();
		self.calculated_syntax_model_for_node(csm, container, elements, ListAdditionChange::new(observable_property, index, node_added))?;
		return CalculatedSyntaxModel::new(elements);
	}

	// Visible for testing
	fn calculated_syntax_model_after_list_addition(&self, container: &Node, observable_property: &ObservableProperty, index: i32, node_added: &Node) -> CalculatedSyntaxModel {
		let csm: CsmElement = ConcreteSyntaxModel::for_class(&container.getClass())?;
		let raw_value: Object = observable_property.get_raw_value(container)?;
		if !(java::lang::instance_of::<NodeList>(raw_value)) {
			return Err(IllegalStateException::new("Expected NodeList, found " + raw_value.getClass().getCanonicalName()));
		}
		let node_list: NodeList<?> = raw_value as NodeList<?>;
		return self.calculated_syntax_model_after_list_addition(csm, observable_property, node_list, index, node_added)?;
	}

	// Visible for testing
	fn calculated_syntax_model_after_list_removal(&self, container: &Node, observable_property: &ObservableProperty, index: i32) -> CalculatedSyntaxModel {
		let csm: CsmElement = ConcreteSyntaxModel::for_class(&container.getClass())?;
		let raw_value: Object = observable_property.get_raw_value(container)?;
		if !(java::lang::instance_of::<NodeList>(raw_value)) {
			return Err(IllegalStateException::new("Expected NodeList, found " + raw_value.getClass().getCanonicalName()));
		}
		let node_list: NodeList<?> = raw_value as NodeList<?>;
		return self.calculated_syntax_model_after_list_removal(csm, observable_property, node_list, index)?;
	}

	// Visible for testing
	fn calculated_syntax_model_after_list_replacement(&self, csm: &CsmElement, observable_property: &ObservableProperty, node_list: &NodeList, index: i32, new_value: &Node) -> CalculatedSyntaxModel {
		let elements: List = LinkedList::new();
		let container: Node = node_list.get_parent_node_for_children();
		self.calculated_syntax_model_for_node(csm, container, elements, ListReplacementChange::new(observable_property, index, new_value))?;
		return CalculatedSyntaxModel::new(elements);
	}
}

/// The ConcreteSyntaxModel represents the general format. This model is a calculated version of the ConcreteSyntaxModel,
/// with no condition, no lists, just tokens and node children.
struct CalculatedSyntaxModel {
	elements: List,
}

impl CalculatedSyntaxModel {
	fn new(elements: &List) -> CalculatedSyntaxModel {
		let mut self_ = CalculatedSyntaxModel {
			elements: null,
		};

		self_.elements = elements;
		self_
	}

	pub fn from(&self, index: i32) -> CalculatedSyntaxModel {
		return CalculatedSyntaxModel::new(ArrayList::new(&self.elements.subList(index, &self.elements.size())));
	}

	pub fn to_string(&self) -> String {
		return "CalculatedSyntaxModel{" + "elements=" + self.elements + '}';
	}

	fn sub(&self, start: i32, end: i32) -> CalculatedSyntaxModel {
		return CalculatedSyntaxModel::new(&self.elements.subList(start, end));
	}

	fn remove_indentation_elements(&self) {
		self.elements.removeIf(|el| java::lang::instance_of::<CsmIndent>(el) || java::lang::instance_of::<CsmUnindent>(el));
	}

	pub fn hash_code(&self) -> i32 {
		return self.elements.hashCode();
	}

	pub fn equals(&self, other: &Object) -> bool {
		if other == null {
			return false;
		}
		if !(java::lang::instance_of::<CalculatedSyntaxModel>(other)) {
			return false;
		}
		return self.elements.equals(other);
	}
}

pub struct CsmChild {
	child: Node,
}

impl CsmChild {
	pub fn get_child(&self) -> Node {
		return self.child;
	}

	fn new(child: &Node) -> CsmChild {
		let mut self_ = CsmChild {
			child: null,
		};

		self_.child = child;
		self_
	}

	pub fn pretty_print(&self, node: &Node, printer: &SourcePrinter) /* thrown(java.lang.UnsupportedOperationException) */ {
		return Err(UnsupportedOperationException::new("The prettyPrint method is not supported or implemented"));
	}

	/*
	         * Verifies if the content of the {@code CsmElement} is the same as the provided {@code TextElement}
	         */
	pub fn is_corresponding_element(&self, text_element: &TextElement) -> bool {
		return (java::lang::instance_of::<ChildTextElement>(text_element)) && (text_element as ChildTextElement).get_child() == self.get_child();
	}

	pub fn to_string(&self) -> String {
		return "child(" + self.child.getClass().getSimpleName() + ")";
	}

	pub fn equals(&self, o: &Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let csm_child: CsmChild = o as CsmChild;
		return self.child.equals(csm_child.child);
	}

	pub fn hash_code(&self) -> i32 {
		return self.child.hash_code();
	}
}

impl CsmElement for CsmChild {}