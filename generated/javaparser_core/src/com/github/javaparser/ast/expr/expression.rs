use crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f;
use crate::com::github::javaparser::token_range::TokenRange;
use crate::com::github::javaparser::ast::all_fields_constructor::AllFieldsConstructor;
use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_types::node_with_optional_scope::NodeWithOptionalScope;
use crate::com::github::javaparser::ast::node_types::node_with_type_arguments::NodeWithTypeArguments;
use crate::com::github::javaparser::ast::visitor::clone_visitor::CloneVisitor;
use crate::com::github::javaparser::metamodel::expression_meta_model::ExpressionMetaModel;
use crate::com::github::javaparser::metamodel::java_parser_meta_model::JavaParserMetaModel;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::Optional;
use java::util::function::Consumer;
use java::util::function::Function;
use java::util::function::Predicate;

/// A base class for all expressions.
/// @author Julio Vilmar Gesser
pub trait Expression: crate::com::github::javaparser::ast::node::Node {
	fn is_annotation_expr(&self) -> bool;
	fn as_annotation_expr(&self) -> crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr;
	fn is_array_access_expr(&self) -> bool;
	fn as_array_access_expr(&self) -> crate::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr;
	fn is_array_creation_expr(&self) -> bool;
	fn as_array_creation_expr(&self) -> crate::com::github::javaparser::ast::expr::array_creation_expr::ArrayCreationExpr;
	fn is_array_initializer_expr(&self) -> bool;
	fn as_array_initializer_expr(&self) -> crate::com::github::javaparser::ast::expr::array_initializer_expr::ArrayInitializerExpr;
	fn is_assign_expr(&self) -> bool;
	fn as_assign_expr(&self) -> crate::com::github::javaparser::ast::expr::assign_expr::AssignExpr;
	fn is_binary_expr(&self) -> bool;
	fn as_binary_expr(&self) -> crate::com::github::javaparser::ast::expr::binary_expr::BinaryExpr;
	fn is_boolean_literal_expr(&self) -> bool;
	fn as_boolean_literal_expr(&self) -> crate::com::github::javaparser::ast::expr::boolean_literal_expr::BooleanLiteralExpr;
	fn is_cast_expr(&self) -> bool;
	fn as_cast_expr(&self) -> crate::com::github::javaparser::ast::expr::cast_expr::CastExpr;
	fn is_char_literal_expr(&self) -> bool;
	fn as_char_literal_expr(&self) -> crate::com::github::javaparser::ast::expr::char_literal_expr::CharLiteralExpr;
	fn is_class_expr(&self) -> bool;
	fn as_class_expr(&self) -> crate::com::github::javaparser::ast::expr::class_expr::ClassExpr;
	fn is_conditional_expr(&self) -> bool;
	fn as_conditional_expr(&self) -> crate::com::github::javaparser::ast::expr::conditional_expr::ConditionalExpr;
	fn is_double_literal_expr(&self) -> bool;
	fn as_double_literal_expr(&self) -> crate::com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr;
	fn is_enclosed_expr(&self) -> bool;
	fn as_enclosed_expr(&self) -> crate::com::github::javaparser::ast::expr::enclosed_expr::EnclosedExpr;
	fn is_field_access_expr(&self) -> bool;
	fn as_field_access_expr(&self) -> crate::com::github::javaparser::ast::expr::field_access_expr::FieldAccessExpr;
	fn is_instance_of_expr(&self) -> bool;
	fn as_instance_of_expr(&self) -> crate::com::github::javaparser::ast::expr::instance_of_expr::InstanceOfExpr;
	fn is_integer_literal_expr(&self) -> bool;
	fn as_integer_literal_expr(&self) -> crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr;
	fn is_lambda_expr(&self) -> bool;
	fn as_lambda_expr(&self) -> crate::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr;
	fn is_literal_expr(&self) -> bool;
	fn as_literal_expr(&self) -> crate::com::github::javaparser::ast::expr::literal_expr::LiteralExpr;
	fn is_literal_string_value_expr(&self) -> bool;
	fn as_literal_string_value_expr(&self) -> crate::com::github::javaparser::ast::expr::literal_string_value_expr::LiteralStringValueExpr;
	fn is_long_literal_expr(&self) -> bool;
	fn as_long_literal_expr(&self) -> crate::com::github::javaparser::ast::expr::long_literal_expr::LongLiteralExpr;
	fn is_marker_annotation_expr(&self) -> bool;
	fn as_marker_annotation_expr(&self) -> crate::com::github::javaparser::ast::expr::marker_annotation_expr::MarkerAnnotationExpr;
	fn is_method_call_expr(&self) -> bool;
	fn as_method_call_expr(&self) -> crate::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr;
	fn is_method_reference_expr(&self) -> bool;
	fn as_method_reference_expr(&self) -> crate::com::github::javaparser::ast::expr::method_reference_expr::MethodReferenceExpr;
	fn is_name_expr(&self) -> bool;
	fn as_name_expr(&self) -> crate::com::github::javaparser::ast::expr::name_expr::NameExpr;
	fn is_normal_annotation_expr(&self) -> bool;
	fn as_normal_annotation_expr(&self) -> crate::com::github::javaparser::ast::expr::normal_annotation_expr::NormalAnnotationExpr;
	fn is_null_literal_expr(&self) -> bool;
	fn as_null_literal_expr(&self) -> crate::com::github::javaparser::ast::expr::null_literal_expr::NullLiteralExpr;
	fn is_object_creation_expr(&self) -> bool;
	fn as_object_creation_expr(&self) -> crate::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr;
	fn is_single_member_annotation_expr(&self) -> bool;
	fn as_single_member_annotation_expr(&self) -> crate::com::github::javaparser::ast::expr::single_member_annotation_expr::SingleMemberAnnotationExpr;
	fn is_string_literal_expr(&self) -> bool;
	fn as_string_literal_expr(&self) -> crate::com::github::javaparser::ast::expr::string_literal_expr::StringLiteralExpr;
	fn is_super_expr(&self) -> bool;
	fn as_super_expr(&self) -> crate::com::github::javaparser::ast::expr::super_expr::SuperExpr;
	fn is_this_expr(&self) -> bool;
	fn as_this_expr(&self) -> crate::com::github::javaparser::ast::expr::this_expr::ThisExpr;
	fn is_type_expr(&self) -> bool;
	fn as_type_expr(&self) -> crate::com::github::javaparser::ast::expr::type_expr::TypeExpr;
	fn is_unary_expr(&self) -> bool;
	fn as_unary_expr(&self) -> crate::com::github::javaparser::ast::expr::unary_expr::UnaryExpr;
	fn is_variable_declaration_expr(&self) -> bool;
	fn as_variable_declaration_expr(&self) -> crate::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr;
	fn if_annotation_expr(&self, action: &java::util::function::Consumer);
	fn if_array_access_expr(&self, action: &java::util::function::Consumer);
	fn if_array_creation_expr(&self, action: &java::util::function::Consumer);
	fn if_array_initializer_expr(&self, action: &java::util::function::Consumer);
	fn if_assign_expr(&self, action: &java::util::function::Consumer);
	fn if_binary_expr(&self, action: &java::util::function::Consumer);
	fn if_boolean_literal_expr(&self, action: &java::util::function::Consumer);
	fn if_cast_expr(&self, action: &java::util::function::Consumer);
	fn if_char_literal_expr(&self, action: &java::util::function::Consumer);
	fn if_class_expr(&self, action: &java::util::function::Consumer);
	fn if_conditional_expr(&self, action: &java::util::function::Consumer);
	fn if_double_literal_expr(&self, action: &java::util::function::Consumer);
	fn if_enclosed_expr(&self, action: &java::util::function::Consumer);
	fn if_field_access_expr(&self, action: &java::util::function::Consumer);
	fn if_instance_of_expr(&self, action: &java::util::function::Consumer);
	fn if_integer_literal_expr(&self, action: &java::util::function::Consumer);
	fn if_lambda_expr(&self, action: &java::util::function::Consumer);
	fn if_literal_expr(&self, action: &java::util::function::Consumer);
	fn if_literal_string_value_expr(&self, action: &java::util::function::Consumer);
	fn if_long_literal_expr(&self, action: &java::util::function::Consumer);
	fn if_marker_annotation_expr(&self, action: &java::util::function::Consumer);
	fn if_method_call_expr(&self, action: &java::util::function::Consumer);
	fn if_method_reference_expr(&self, action: &java::util::function::Consumer);
	fn if_name_expr(&self, action: &java::util::function::Consumer);
	fn if_normal_annotation_expr(&self, action: &java::util::function::Consumer);
	fn if_null_literal_expr(&self, action: &java::util::function::Consumer);
	fn if_object_creation_expr(&self, action: &java::util::function::Consumer);
	fn if_single_member_annotation_expr(&self, action: &java::util::function::Consumer);
	fn if_string_literal_expr(&self, action: &java::util::function::Consumer);
	fn if_super_expr(&self, action: &java::util::function::Consumer);
	fn if_this_expr(&self, action: &java::util::function::Consumer);
	fn if_type_expr(&self, action: &java::util::function::Consumer);
	fn if_unary_expr(&self, action: &java::util::function::Consumer);
	fn if_variable_declaration_expr(&self, action: &java::util::function::Consumer);
	/// returns the type associated with the node.
	fn calculate_resolved_type(&self) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
	fn to_annotation_expr(&self) -> java::util::Optional;
	fn to_array_access_expr(&self) -> java::util::Optional;
	fn to_array_creation_expr(&self) -> java::util::Optional;
	fn to_array_initializer_expr(&self) -> java::util::Optional;
	fn to_assign_expr(&self) -> java::util::Optional;
	fn to_binary_expr(&self) -> java::util::Optional;
	fn to_boolean_literal_expr(&self) -> java::util::Optional;
	fn to_cast_expr(&self) -> java::util::Optional;
	fn to_char_literal_expr(&self) -> java::util::Optional;
	fn to_class_expr(&self) -> java::util::Optional;
	fn to_conditional_expr(&self) -> java::util::Optional;
	fn to_double_literal_expr(&self) -> java::util::Optional;
	fn to_enclosed_expr(&self) -> java::util::Optional;
	fn to_field_access_expr(&self) -> java::util::Optional;
	fn to_instance_of_expr(&self) -> java::util::Optional;
	fn to_integer_literal_expr(&self) -> java::util::Optional;
	fn to_lambda_expr(&self) -> java::util::Optional;
	fn to_literal_expr(&self) -> java::util::Optional;
	fn to_literal_string_value_expr(&self) -> java::util::Optional;
	fn to_long_literal_expr(&self) -> java::util::Optional;
	fn to_marker_annotation_expr(&self) -> java::util::Optional;
	fn to_method_call_expr(&self) -> java::util::Optional;
	fn to_method_reference_expr(&self) -> java::util::Optional;
	fn to_name_expr(&self) -> java::util::Optional;
	fn to_normal_annotation_expr(&self) -> java::util::Optional;
	fn to_null_literal_expr(&self) -> java::util::Optional;
	fn to_object_creation_expr(&self) -> java::util::Optional;
	fn to_single_member_annotation_expr(&self) -> java::util::Optional;
	fn to_string_literal_expr(&self) -> java::util::Optional;
	fn to_super_expr(&self) -> java::util::Optional;
	fn to_this_expr(&self) -> java::util::Optional;
	fn to_type_expr(&self) -> java::util::Optional;
	fn to_unary_expr(&self) -> java::util::Optional;
	fn to_variable_declaration_expr(&self) -> java::util::Optional;
	fn is_switch_expr(&self) -> bool;
	fn as_switch_expr(&self) -> crate::com::github::javaparser::ast::expr::switch_expr::SwitchExpr;
	fn to_switch_expr(&self) -> java::util::Optional;
	fn if_switch_expr(&self, action: &java::util::function::Consumer);
	fn is_text_block_literal_expr(&self) -> bool;
	fn as_text_block_literal_expr(&self) -> crate::com::github::javaparser::ast::expr::text_block_literal_expr::TextBlockLiteralExpr;
	fn to_text_block_literal_expr(&self) -> java::util::Optional;
	fn if_text_block_literal_expr(&self, action: &java::util::function::Consumer);
	/// See https://docs.oracle.com/javase/specs/jls/se8/html/jls-15.html#jls-15.2
	/// @return true if the expression is a standalone expression
	fn is_standalone_expression(&self) -> bool;
	/// See https://docs.oracle.com/javase/specs/jls/se8/html/jls-15.html#jls-15.2
	/// @return true if the expression is a poly expression
	fn is_poly_expression(&self) -> bool;
	/*
	     * 6.5.6.2. Qualified Expression Names
	     * https://docs.oracle.com/javase/specs/jls/se7/html/jls-6.html#jls-6.5.6.2
	     */
	fn is_qualified(&self) -> bool;
	/*
	     * Verify if the parent node is an assignment context.
	     */
	fn appears_in_assignment_context(&self) -> bool;
	/*
	     * Returns true if the expression is an assignment context. Default is false.
	     * https://docs.oracle.com/javase/specs/jls/se8/html/jls-5.html#jls-5.2
	     * 5.2. Assignment Contexts: Assignment contexts allow the value of an expression to be assigned (§15.26) to a variable;...
	     */
	fn is_assignment_context(&self) -> bool;
	/*
	     * Verify if the parent node is an invocation context.
	     */
	fn appears_in_invocation_context(&self) -> bool;
	/*
	     * Returns true if the expression is an invocation context. Default is false.
	     * https://docs.oracle.com/javase/specs/jls/se8/html/jls-5.html#jls-5.3
	     * 5.3. Invocation Contexts
	     */
	fn is_invocation_context(&self) -> bool;
	/*
	     * returns true if the scope of this expression does not define an type argument or if the expression has not a scope (the expression is not qualified)
	     * or if there is a scope it uses <> to elide class type arguments
	     * For exemple :
	     * m()      ==> true because there is no scope
	     * a.m()    ==> true because the scope has no type arguments
	     * a<>.m()  ==> true because the type argument is elided
	     * a<T>.m() ==> false because the type argument is not elided
	     */
	fn elides_type_arguments(&self) -> bool;
	fn is_type_pattern_expr(&self) -> bool;
	fn as_type_pattern_expr(&self) -> crate::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr;
	fn to_type_pattern_expr(&self) -> java::util::Optional;
	fn if_type_pattern_expr(&self, action: &java::util::function::Consumer);
	fn is_component_pattern_expr(&self) -> bool;
	fn as_component_pattern_expr(&self) -> crate::com::github::javaparser::ast::expr::component_pattern_expr::ComponentPatternExpr;
	fn to_component_pattern_expr(&self) -> java::util::Optional;
	fn if_component_pattern_expr(&self, action: &java::util::function::Consumer);
	fn is_record_pattern_expr(&self) -> bool;
	fn as_record_pattern_expr(&self) -> crate::com::github::javaparser::ast::expr::record_pattern_expr::RecordPatternExpr;
	fn to_record_pattern_expr(&self) -> java::util::Optional;
	fn if_record_pattern_expr(&self, action: &java::util::function::Consumer);
	fn is_match_all_pattern_expr(&self) -> bool;
	fn as_match_all_pattern_expr(&self) -> crate::com::github::javaparser::ast::expr::match_all_pattern_expr::MatchAllPatternExpr;
	fn to_match_all_pattern_expr(&self) -> java::util::Optional;
	fn if_match_all_pattern_expr(&self, action: &java::util::function::Consumer);
	fn is_pattern_expr(&self) -> bool;
	fn as_pattern_expr(&self) -> crate::com::github::javaparser::ast::expr::pattern_expr::PatternExpr;
	fn to_pattern_expr(&self) -> java::util::Optional;
	fn if_pattern_expr(&self, action: &java::util::function::Consumer);
}

pub struct Expression {
	base: crate::com::github::javaparser::ast::node::Node,
}

impl crate::com::github::javaparser::ast::node::Node for Expression {
	/// Called in every constructor for node specific code.
	/// It can't be written in the constructor itself because it will
	/// be overwritten during code generation.
	fn custom_initialization(&self) {}
	/*
	     * If there is a printer defined in CompilationUnit, returns it
	     * else create a new DefaultPrettyPrinter with default parameters
	     */
	fn get_printer(&self) -> crate::com::github::javaparser::printer::printer::Printer { self.find_compilation_unit().map(|c| c.get_printer()?).orElseGet(|| self.create_default_printer()) }
	/*
	     * If there is a printer defined in CompilationUnit, returns it
	     * else create a new DefaultPrettyPrinter with default parameters
	     */
	fn get_printer(&self) -> crate::com::github::javaparser::printer::printer::Printer { self.find_compilation_unit().map(|c| c.get_printer()?).orElseGet(|| self.create_default_printer()) }
	fn create_default_printer(&self) -> crate::com::github::javaparser::printer::printer::Printer { self.create_default_printer(&self.get_default_printer_configuration()) }
	fn create_default_printer(&self) -> crate::com::github::javaparser::printer::printer::Printer { self.create_default_printer(&self.get_default_printer_configuration()) }
	/*
	     * returns a default printer configuration
	     */
	fn get_default_printer_configuration(&self) -> crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration { DefaultPrinterConfiguration::new() }
	/// This is a comment associated with this node.
	/// @return comment property
	fn get_comment(&self) -> java::util::Optional { Optional::ofNullable(self.base.comment) }
	/// @return the range of characters in the source code that this node covers.
	fn get_range(&self) -> java::util::Optional { Optional::ofNullable(self.base.range) }
	/// @return the range of tokens that this node covers.
	fn get_token_range(&self) -> java::util::Optional { Optional::ofNullable(self.base.token_range) }
	fn set_token_range(&mut self, token_range: &crate::com::github::javaparser::token_range::TokenRange) -> crate::com::github::javaparser::ast::node::Node {
		self.base.tokenRange = token_range;
		if token_range == null || !(token_range.get_begin().has_range() && token_range.get_end().has_range()) {
			self.base.range = null;
		} else {
			self.base.range = Range::new(token_range.get_begin().get_range().get().begin, token_range.get_end().get_range().get().end);
		}
		return self;
	}
	/// @param range the range of characters in the source code that this node covers. null can be used to indicate that
	/// no range information is known, or that it is not of interest.
	fn set_range(&mut self, range: &crate::com::github::javaparser::range::Range) -> crate::com::github::javaparser::ast::node::Node {
		if self.base.range == range {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Range, self.base.range, range);
		self.base.range = range;
		return self;
	}
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_comment(&mut self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) -> crate::com::github::javaparser::ast::node::Node {
		if self.base.comment == comment {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, self.base.comment, comment);
		if self.base.comment != null {
			self.base.comment.set_commented_node(null)?;
		}
		self.base.comment = comment;
		if comment != null {
			self.base.comment.set_commented_node(self)?;
		}
		return self;
	}
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_line_comment(&mut self, comment: &java::lang::String) -> crate::com::github::javaparser::ast::node::Node { self.set_comment(LineComment::new(comment))? }
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_block_comment(&mut self, comment: &java::lang::String) -> crate::com::github::javaparser::ast::node::Node { self.set_comment(BlockComment::new(comment))? }
	/// @return pretty printed source code for this node and its children.
	fn to_string(&self) -> java::lang::String {
		let printer: Printer = self.get_printer()?;
		if self.contains_data(crate::com::github::javaparser::ast::node::LINE_SEPARATOR_KEY) {
			let line_separator: LineSeparator = self.get_line_ending_style_or_default(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
			if java::lang::instance_of::<ConfigurablePrinter>(printer) {
				let configurable_printer: ConfigurablePrinter = printer as ConfigurablePrinter;
				let config: PrinterConfiguration = configurable_printer.get_configuration();
				if config != null {
					config.add_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::EndOfLineCharacter, &line_separator.as_raw_string()));
					configurable_printer.set_configuration(config);
				}
			}
		}
		return printer.print(self);
	}
	/// @return pretty printed source code for this node and its children.
	fn to_string(&self) -> java::lang::String {
		let printer: Printer = self.get_printer()?;
		if self.contains_data(crate::com::github::javaparser::ast::node::LINE_SEPARATOR_KEY) {
			let line_separator: LineSeparator = self.get_line_ending_style_or_default(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
			if java::lang::instance_of::<ConfigurablePrinter>(printer) {
				let configurable_printer: ConfigurablePrinter = printer as ConfigurablePrinter;
				let config: PrinterConfiguration = configurable_printer.get_configuration();
				if config != null {
					config.add_option(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::EndOfLineCharacter, &line_separator.as_raw_string()));
					configurable_printer.set_configuration(config);
				}
			}
		}
		return printer.print(self);
	}
	fn hash_code(&self) -> i32 { HashCodeVisitor::hash_code(self) }
	fn equals(&self, obj: &java::lang::Object) -> bool {
		if !(java::lang::instance_of::<Node>(obj)) {
			return false;
		}
		return EqualsVisitor::equals(self, obj as Node);
	}
	fn get_parent_node(&self) -> java::util::Optional { Optional::ofNullable(self.base.parent_node) }
	/// Contains all nodes that have this node set as their parent.
	/// You can add and remove nodes from this list by adding or removing nodes from the fields of this node.
	/// @return all nodes that have this node as their parent.
	fn get_child_nodes(&self) -> java::util::List { java::util::Collections::unmodifiableList(self.base.child_nodes) }
	fn add_orphan_comment(&self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) {
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, null, comment);
		self.base.orphan_comments.add(comment);
		comment.set_parent_node(self);
	}
	fn remove_orphan_comment(&self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) -> bool {
		let removed: bool = self.base.orphan_comments.remove(comment);
		if removed {
			self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, comment, null);
			comment.set_parent_node(null);
			self.base.orphan_comments.trimToSize();
		}
		return removed;
	}
	/// This is a list of Comment which are inside the node and are not associated
	/// with any meaningful AST Node.
	/// <p>
	/// For example, comments at the end of methods (immediately before the parenthesis)
	/// or at the end of CompilationUnit are orphan comments.
	/// <p>
	/// When more than one comment preceeds a statement, the one immediately preceding it
	/// it is associated with the statements, while the others are orphans.
	/// <p>
	/// Changes to this list are not persisted.
	/// @return all comments that cannot be attributed to a concept
	fn get_orphan_comments(&self) -> java::util::List { java::util::Collections::unmodifiableList(self.base.orphan_comments) }
	/// This is the list of Comment which are contained in the Node either because
	/// they are properly associated to one of its children or because they are floating
	/// around inside the Node
	/// @return all Comments within the node as a list
	fn get_all_contained_comments(&self) -> java::util::List {
		let comments: List = LinkedList::new(self.base.orphan_comments);
		for child in self.get_child_nodes() {
			child.get_comment().ifPresent(comments::add);
			comments.addAll(&child.get_all_contained_comments());
		}
		return comments;
	}
	/// Assign a new parent to this node, removing it
	/// from the list of children of the previous parent, if any.
	/// @param newParentNode node to be set as parent
	fn set_parent_node(&mut self, new_parent_node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::node::Node {
		if new_parent_node == self.base.parent_node {
			return self;
		}
		self.base.observers.forEach(|o| o.parent_change(self, self.base.parent_node, new_parent_node));
		// remove from old parent, if any
		if self.base.parent_node != null {
			/* final */ let parent_child_nodes: ArrayList = self.base.parent_node.childNodes;
			for i in 0..parent_child_nodes.size() {
				if parent_child_nodes.get(i) == self {
					parent_child_nodes.remove(i);
				}
			}
			parent_child_nodes.trimToSize();
		}
		self.base.parent_node = new_parent_node;
		// add to new parent, if any
		if self.base.parent_node != null {
			self.base.parent_node.childNodes.add(self);
		}
		return self;
	}
	fn set_as_parent_node_of(&self, child_node: &crate::com::github::javaparser::ast::node::Node) {
		if child_node != null {
			child_node.set_parent_node(&self.get_parent_node_for_children());
		}
	}
	fn try_add_import_to_parent_compilation_unit(&self, clazz: &java::lang::Class) { self.find_ancestor(java::lang::class_of::<CompilationUnit>()).if_present(|p| p.add_import(clazz)) }
	/// Recursively finds all nodes of a certain type.
	/// @param clazz the type of node to find.
	/// @deprecated use {@link Node#findAll(Class)} but be aware that findAll also considers the initial node.
	fn get_child_nodes_by_type<N>(&self, clazz: &java::lang::Class) -> java::util::List {
		let nodes: List = ArrayList::new();
		for child in self.get_child_nodes() {
			if clazz.isInstance(child) {
				nodes.add(&clazz.cast(child));
			}
			nodes.addAll(&child.get_child_nodes_by_type(clazz));
		}
		return nodes;
	}
	/// @deprecated use {@link Node#findAll(Class)} but be aware that findAll also considers the initial node.
	fn get_nodes_by_type<N>(&self, clazz: &java::lang::Class) -> java::util::List { self.get_child_nodes_by_type(clazz) }
	/// Gets data for this node using the given key.
	/// @param <M> The type of the data.
	/// @param key The key for the data
	/// @return The data.
	/// @throws IllegalStateException if the key was not set in this node.
	/// @see Node#containsData(DataKey)
	/// @see DataKey
	fn get_data<M>(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) -> M {
		if self.base.data == null {
			return Err(IllegalStateException::new("No data of this type found. Use containsData to check for this first."));
		}
		let value: M = self.base.data.get(key) as M;
		if value == null {
			return Err(IllegalStateException::new("No data of this type found. Use containsData to check for this first."));
		}
		return value;
	}
	/// Gets data for this node using the given key or returns an {@code Optional.empty()}.
	/// @param <M> The type of the data.
	/// @param key The key for the data
	/// @return The data.
	/// @see DataKey
	fn find_data<M>(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) -> java::util::Optional {
		if self.contains_data(key) {
			return Optional::of(&self.get_data(key)?);
		}
		return Optional::empty();
	}
	/// This method was added to support the clone method.
	/// @return all known data keys.
	fn get_data_keys(&self) -> java::util::Set {
		if self.base.data == null {
			return java::util::Collections::emptySet();
		}
		return self.base.data.keySet();
	}
	/// Sets data for this node using the given key.
	/// For information on creating DataKey, see {@link DataKey}.
	/// @param <M>    The type of data
	/// @param key    The singleton key for the data
	/// @param object The data object
	/// @see DataKey
	fn set_data<M>(&mut self, key: &crate::com::github::javaparser::ast::data_key::DataKey, object: M) {
		if self.base.data == null {
			self.base.data = IdentityHashMap::new();
		}
		self.base.data.put(key, object);
	}
	/// @return does this node have data for this key?
	/// @see DataKey
	fn contains_data(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) -> bool {
		if self.base.data == null {
			return false;
		}
		return self.base.data.containsKey(key);
	}
	/// Remove data by key.
	/// @see DataKey
	fn remove_data(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) {
		if self.base.data != null {
			self.base.data.remove(key);
		}
	}
	/// Try to remove this node from the parent
	/// @return true if removed, false if it is a required property of the parent, or if the parent isn't set.
	/// @throws RuntimeException if it fails in an unexpected way
	fn remove(&mut self) -> bool {
		if self.base.parent_node == null {
			return false;
		}
		return self.base.parent_node.remove(self);
	}
	/// Try to replace this node in the parent with the supplied node.
	/// @return true if removed, or if the parent isn't set.
	/// @throws RuntimeException if it fails in an unexpected way
	fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if self.base.parent_node == null {
			return false;
		}
		return self.base.parent_node.replace(self, node)?;
	}
	/// Forcibly removes this node from the AST.
	/// If it cannot be removed from the parent with remove(),
	/// it will try to remove its parent instead,
	/// until it finds a node that can be removed,
	/// or no parent can be found.
	/// <p>
	/// Since everything at CompilationUnit level is removable,
	/// this method will only (silently) fail when the node is in a detached AST fragment.
	fn remove_forced(&mut self) {
		if !self.remove() {
			self.get_parent_node().ifPresent(Node::remove);
		}
	}
	fn get_parent_node_for_children(&self) -> crate::com::github::javaparser::ast::node::Node { self }
	fn set_as_parent_node_of(&self, child_node: &crate::com::github::javaparser::ast::node::Node) {
		if child_node != null {
			child_node.set_parent_node(&self.get_parent_node_for_children());
		}
	}
	fn notify_property_change<P>(&self, property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, old_value: P, new_value: P) { self.base.observers.forEach(|o| o.property_change(self, property, old_value, new_value)) }
	fn unregister(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		self.base.observers.remove(observer);
		self.base.observers.trimToSize();
	}
	fn register(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		// In this case we use a List instead of Set to save on memory space.
		if !self.base.observers.contains(observer) {
			self.base.observers.add(observer);
		}
	}
	fn register(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		// In this case we use a List instead of Set to save on memory space.
		if !self.base.observers.contains(observer) {
			self.base.observers.add(observer);
		}
	}
	/// Register the observer for the current node and all the contained node and nodelists, recursively.
	fn register_for_subtree(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) /* thrown(java.lang.NoSuchFieldError | java.lang.RuntimeException) */ {
		self.register(observer);
		self.get_child_nodes().forEach(|c| c.register_for_subtree(observer)?);
		for property in self.get_meta_model().get_all_property_meta_models() {
			if property.is_node_list() {
				let node_list: NodeList<?> = property.get_value(self)? as NodeList<?>;
				if node_list != null {
					node_list.register(observer);
				}
			}
		}
	}
	fn is_registered(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) -> bool { self.base.observers.contains(observer) }
	/// Try to remove this node from the parent
	/// @return true if removed, false if it is a required property of the parent, or if the parent isn't set.
	/// @throws RuntimeException if it fails in an unexpected way
	fn remove(&mut self) -> bool {
		if self.base.parent_node == null {
			return false;
		}
		return self.base.parent_node.remove(self);
	}
	fn remove_comment(&mut self) -> crate::com::github::javaparser::ast::node::Node { self.set_comment(null as Comment)? }
	fn clone(&self) -> crate::com::github::javaparser::ast::expr::expression::Expression { self.accept(CloneVisitor::new(), null) as Expression }
	fn get_meta_model(&self) -> crate::com::github::javaparser::metamodel::expression_meta_model::ExpressionMetaModel { crate::com::github::javaparser::metamodel::java_parser_meta_model::expressionMetaModel }
	/// @return whether this node was successfully parsed or not.
	/// If it was not, only the range and tokenRange fields will be valid.
	fn get_parsed(&self) -> crate::com::github::javaparser::ast::node::Parsedness { self.base.parsed }
	/// Used by the parser to flag unparsable nodes.
	fn set_parsed(&mut self, parsed: &crate::com::github::javaparser::ast::node::Parsedness) -> crate::com::github::javaparser::ast::node::Node {
		self.base.parsed = parsed;
		return self;
	}
	/// Try to replace this node in the parent with the supplied node.
	/// @return true if removed, or if the parent isn't set.
	/// @throws RuntimeException if it fails in an unexpected way
	fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if self.base.parent_node == null {
			return false;
		}
		return self.base.parent_node.replace(self, node)?;
	}
	/// Finds the root node of this AST by finding the topmost parent.
	fn find_root_node(&self) -> crate::com::github::javaparser::ast::node::Node {
		let mut n: Node = self;
		while n.get_parent_node().isPresent() {
			n = n.get_parent_node().get();
		}
		return n;
	}
	/// @return the containing CompilationUnit, or empty if this node is not inside a compilation unit.
	fn find_compilation_unit(&self) -> java::util::Optional {
		let root_node: Node = self.find_root_node();
		if java::lang::instance_of::<CompilationUnit>(root_node) {
			return Optional::of(root_node as CompilationUnit);
		}
		return Optional::empty();
	}
	fn get_line_ending_style_or_default(&self, default_line_separator: &crate::com::github::javaparser::utils::line_separator::LineSeparator) -> crate::com::github::javaparser::utils::line_separator::LineSeparator {
		if self.get_line_ending_style()?.is_standard_eol() {
			return self.get_line_ending_style()?;
		}
		return default_line_separator;
	}
	fn get_line_ending_style(&self) -> crate::com::github::javaparser::utils::line_separator::LineSeparator {
		let mut current: Node = self;
		// First check this node
		if current.contains_data(crate::com::github::javaparser::ast::node::LINE_SEPARATOR_KEY) {
			let line_separator: LineSeparator = current.get_data(crate::com::github::javaparser::ast::node::LINE_SEPARATOR_KEY)?;
			return line_separator;
		}
		// Then check parent/ancestor nodes
		while current.get_parent_node().isPresent() {
			current = current.get_parent_node().get();
			if current.contains_data(crate::com::github::javaparser::ast::node::LINE_SEPARATOR_KEY) {
				return current.get_data(crate::com::github::javaparser::ast::node::LINE_SEPARATOR_KEY)?;
			}
		}
		// Default to the system line separator if it's not already set within the parsed node/code.
		return crate::com::github::javaparser::utils::line_separator::LineSeparator::System;
	}
	fn get_symbol_resolver(&self) -> crate::com::github::javaparser::resolution::symbol_resolver::SymbolResolver { self.find_compilation_unit().map(|cu| {
		if cu.contains_data(crate::com::github::javaparser::ast::node::SYMBOL_RESOLVER_KEY) {
			return cu.get_data(crate::com::github::javaparser::ast::node::SYMBOL_RESOLVER_KEY)?;
		}
		return Err(IllegalStateException::new("Symbol resolution not configured: to configure consider setting a SymbolResolver in the ParserConfiguration"));
	}).orElseThrow(|| IllegalStateException::new("The node is not inserted in a CompilationUnit")) }
	fn tree_iterator(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal) -> java::util::Iterator {
		match traversal {
			TreeTraversal::Breadthfirst => BreadthFirstIterator::new(self),
			TreeTraversal::Postorder => PostOrderIterator::new(self),
			TreeTraversal::Preorder => PreOrderIterator::new(self),
			TreeTraversal::DirectChildren => DirectChildrenIterator::new(self),
			TreeTraversal::Parents => ParentsVisitor::new(self),
			_ => {
				return Err(IllegalArgumentException::new("Unknown traversal choice."));
			}
		}
	}
	fn tree_iterable(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal) -> java::lang::Iterable { || self.tree_iterator(traversal)? }
	/// Make a stream of nodes using traversal algorithm "traversal".
	fn stream(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal) -> java::util::stream::Stream { StreamSupport::stream(&Spliterators::spliteratorUnknownSize(&self.tree_iterator(traversal)?, NONNULL | DISTINCT), false) }
	/// Make a stream of nodes using traversal algorithm "traversal".
	fn stream(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal) -> java::util::stream::Stream { StreamSupport::stream(&Spliterators::spliteratorUnknownSize(&self.tree_iterator(traversal)?, NONNULL | DISTINCT), false) }
	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	fn walk(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal, consumer: &java::util::function::Consumer) /* thrown(java.lang.IllegalArgumentException) */ {
		// Could be implemented as a call to the above walk method, but this is a little more efficient.
		for node in self.tree_iterable(traversal)? {
			consumer.accept(node);
		}
	}
	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	fn walk(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal, consumer: &java::util::function::Consumer) /* thrown(java.lang.IllegalArgumentException) */ {
		// Could be implemented as a call to the above walk method, but this is a little more efficient.
		for node in self.tree_iterable(traversal)? {
			consumer.accept(node);
		}
	}
	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	fn walk(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal, consumer: &java::util::function::Consumer) /* thrown(java.lang.IllegalArgumentException) */ {
		// Could be implemented as a call to the above walk method, but this is a little more efficient.
		for node in self.tree_iterable(traversal)? {
			consumer.accept(node);
		}
	}
	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	fn find_all<T>(&self, node_type: &java::lang::Class) -> java::util::List {
		/* final */ let found: List = ArrayList::new();
		self.walk(node_type, found::add)?;
		return found;
	}
	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	fn find_all<T>(&self, node_type: &java::lang::Class) -> java::util::List {
		/* final */ let found: List = ArrayList::new();
		self.walk(node_type, found::add)?;
		return found;
	}
	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	fn find_all<T>(&self, node_type: &java::lang::Class) -> java::util::List {
		/* final */ let found: List = ArrayList::new();
		self.walk(node_type, found::add)?;
		return found;
	}
	/// Walks the AST, applying the function for every node, with traversal algorithm "traversal". If the function
	/// returns something else than null, the traversal is stopped and the function result is returned. <br>This is the
	/// most general findFirst method. All other findFirst methods are based on this.
	fn find_first<T>(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal, consumer: &java::util::function::Function) -> java::util::Optional {
		for node in self.tree_iterable(traversal)? {
			/* final */ let result: Optional = consumer.apply(node);
			if result.isPresent() {
				return result;
			}
		}
		return Optional::empty();
	}
	/// Walks the AST, applying the function for every node, with traversal algorithm "traversal". If the function
	/// returns something else than null, the traversal is stopped and the function result is returned. <br>This is the
	/// most general findFirst method. All other findFirst methods are based on this.
	fn find_first<T>(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal, consumer: &java::util::function::Function) -> java::util::Optional {
		for node in self.tree_iterable(traversal)? {
			/* final */ let result: Optional = consumer.apply(node);
			if result.isPresent() {
				return result;
			}
		}
		return Optional::empty();
	}
	/// Walks the AST, applying the function for every node, with traversal algorithm "traversal". If the function
	/// returns something else than null, the traversal is stopped and the function result is returned. <br>This is the
	/// most general findFirst method. All other findFirst methods are based on this.
	fn find_first<T>(&self, traversal: &crate::com::github::javaparser::ast::node::TreeTraversal, consumer: &java::util::function::Function) -> java::util::Optional {
		for node in self.tree_iterable(traversal)? {
			/* final */ let result: Optional = consumer.apply(node);
			if result.isPresent() {
				return result;
			}
		}
		return Optional::empty();
	}
	/*
	     * Find a node by a range. The search is performed on the current node and its children.
	     */
	fn find_by_range(&self, range: &crate::com::github::javaparser::range::Range) -> java::util::Optional {
		if self.is_phantom() {
			return Optional::empty();
		}
		if !self.has_range() {
			return Optional::empty();
		}
		if !self.get_range().get().contains(range) {
			return Optional::empty();
		}
		for child in self.get_child_nodes() {
			let found: Optional = child.find_by_range(range);
			if found.isPresent() {
				return found;
			}
		}
		return Optional::of(self);
	}
	/// Determines whether this node is an ancestor of the given node. A node is <i>not</i> an ancestor of itself.
	/// @param descendant the node for which to determine whether it has this node as an ancestor.
	/// @return {@code true} if this node is an ancestor of the given node, and {@code false} otherwise.
	/// @see HasParentNode#isDescendantOf(Node)
	fn is_ancestor_of(&self, descendant: &crate::com::github::javaparser::ast::node::Node) -> bool { self != descendant && self.find_first(java::lang::class_of::<Node>(), |n| n == descendant)?.isPresent() }
	/*
	     * Returns true if the node has an (optional) scope expression eg. method calls (object.method())
	     */
	fn has_scope(&self) -> bool { (java::lang::class_of::<NodeWithOptionalScope>().isAssignableFrom(&self.getClass()) && (self as NodeWithOptionalScope).get_scope().isPresent()) || (java::lang::class_of::<NodeWithScope>().isAssignableFrom(&self.getClass()) && (self as NodeWithScope).get_scope() != null) }
	/*
	     * A "phantom" node, is a node that is not really an AST node (like the fake type of variable in FieldDeclaration or an UnknownType)
	     */
	fn is_phantom(&self) -> bool { self.is_phantom(self)? }
	/*
	     * A "phantom" node, is a node that is not really an AST node (like the fake type of variable in FieldDeclaration or an UnknownType)
	     */
	fn is_phantom(&self) -> bool { self.is_phantom(self)? }
	/// A node contained in a phantom node is also a phantom node. We limit how many levels up we check just for performance reasons.
	fn in_phantom_node(&self, node: &crate::com::github::javaparser::ast::node::Node, levels: i32) -> bool { node.get_parent_node().isPresent() && (self.is_phantom(&node.get_parent_node().get())? || self.in_phantom_node(&node.get_parent_node().get(), levels - 1)?) }
}

impl crate::com::github::javaparser::ast::expr::expression::Expression for Expression {
	fn is_annotation_expr(&self) -> bool { false }
	fn as_annotation_expr(&self) -> crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not AnnotationExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_array_access_expr(&self) -> bool { false }
	fn as_array_access_expr(&self) -> crate::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ArrayAccessExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_array_creation_expr(&self) -> bool { false }
	fn as_array_creation_expr(&self) -> crate::com::github::javaparser::ast::expr::array_creation_expr::ArrayCreationExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ArrayCreationExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_array_initializer_expr(&self) -> bool { false }
	fn as_array_initializer_expr(&self) -> crate::com::github::javaparser::ast::expr::array_initializer_expr::ArrayInitializerExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ArrayInitializerExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_assign_expr(&self) -> bool { false }
	fn as_assign_expr(&self) -> crate::com::github::javaparser::ast::expr::assign_expr::AssignExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not AssignExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_binary_expr(&self) -> bool { false }
	fn as_binary_expr(&self) -> crate::com::github::javaparser::ast::expr::binary_expr::BinaryExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not BinaryExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_boolean_literal_expr(&self) -> bool { false }
	fn as_boolean_literal_expr(&self) -> crate::com::github::javaparser::ast::expr::boolean_literal_expr::BooleanLiteralExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not BooleanLiteralExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_cast_expr(&self) -> bool { false }
	fn as_cast_expr(&self) -> crate::com::github::javaparser::ast::expr::cast_expr::CastExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not CastExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_char_literal_expr(&self) -> bool { false }
	fn as_char_literal_expr(&self) -> crate::com::github::javaparser::ast::expr::char_literal_expr::CharLiteralExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not CharLiteralExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_class_expr(&self) -> bool { false }
	fn as_class_expr(&self) -> crate::com::github::javaparser::ast::expr::class_expr::ClassExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ClassExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_conditional_expr(&self) -> bool { false }
	fn as_conditional_expr(&self) -> crate::com::github::javaparser::ast::expr::conditional_expr::ConditionalExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ConditionalExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_double_literal_expr(&self) -> bool { false }
	fn as_double_literal_expr(&self) -> crate::com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not DoubleLiteralExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_enclosed_expr(&self) -> bool { false }
	fn as_enclosed_expr(&self) -> crate::com::github::javaparser::ast::expr::enclosed_expr::EnclosedExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not EnclosedExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_field_access_expr(&self) -> bool { false }
	fn as_field_access_expr(&self) -> crate::com::github::javaparser::ast::expr::field_access_expr::FieldAccessExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not FieldAccessExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_instance_of_expr(&self) -> bool { false }
	fn as_instance_of_expr(&self) -> crate::com::github::javaparser::ast::expr::instance_of_expr::InstanceOfExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not InstanceOfExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_integer_literal_expr(&self) -> bool { false }
	fn as_integer_literal_expr(&self) -> crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not IntegerLiteralExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_lambda_expr(&self) -> bool { false }
	fn as_lambda_expr(&self) -> crate::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not LambdaExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_literal_expr(&self) -> bool { false }
	fn as_literal_expr(&self) -> crate::com::github::javaparser::ast::expr::literal_expr::LiteralExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not LiteralExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_literal_string_value_expr(&self) -> bool { false }
	fn as_literal_string_value_expr(&self) -> crate::com::github::javaparser::ast::expr::literal_string_value_expr::LiteralStringValueExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not LiteralStringValueExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_long_literal_expr(&self) -> bool { false }
	fn as_long_literal_expr(&self) -> crate::com::github::javaparser::ast::expr::long_literal_expr::LongLiteralExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not LongLiteralExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_marker_annotation_expr(&self) -> bool { false }
	fn as_marker_annotation_expr(&self) -> crate::com::github::javaparser::ast::expr::marker_annotation_expr::MarkerAnnotationExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not MarkerAnnotationExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_method_call_expr(&self) -> bool { false }
	fn as_method_call_expr(&self) -> crate::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not MethodCallExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_method_reference_expr(&self) -> bool { false }
	fn as_method_reference_expr(&self) -> crate::com::github::javaparser::ast::expr::method_reference_expr::MethodReferenceExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not MethodReferenceExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_name_expr(&self) -> bool { false }
	fn as_name_expr(&self) -> crate::com::github::javaparser::ast::expr::name_expr::NameExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not NameExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_normal_annotation_expr(&self) -> bool { false }
	fn as_normal_annotation_expr(&self) -> crate::com::github::javaparser::ast::expr::normal_annotation_expr::NormalAnnotationExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not NormalAnnotationExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_null_literal_expr(&self) -> bool { false }
	fn as_null_literal_expr(&self) -> crate::com::github::javaparser::ast::expr::null_literal_expr::NullLiteralExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not NullLiteralExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_object_creation_expr(&self) -> bool { false }
	fn as_object_creation_expr(&self) -> crate::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ObjectCreationExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_single_member_annotation_expr(&self) -> bool { false }
	fn as_single_member_annotation_expr(&self) -> crate::com::github::javaparser::ast::expr::single_member_annotation_expr::SingleMemberAnnotationExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not SingleMemberAnnotationExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_string_literal_expr(&self) -> bool { false }
	fn as_string_literal_expr(&self) -> crate::com::github::javaparser::ast::expr::string_literal_expr::StringLiteralExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not StringLiteralExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_super_expr(&self) -> bool { false }
	fn as_super_expr(&self) -> crate::com::github::javaparser::ast::expr::super_expr::SuperExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not SuperExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_this_expr(&self) -> bool { false }
	fn as_this_expr(&self) -> crate::com::github::javaparser::ast::expr::this_expr::ThisExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ThisExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_type_expr(&self) -> bool { false }
	fn as_type_expr(&self) -> crate::com::github::javaparser::ast::expr::type_expr::TypeExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not TypeExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_unary_expr(&self) -> bool { false }
	fn as_unary_expr(&self) -> crate::com::github::javaparser::ast::expr::unary_expr::UnaryExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not UnaryExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_variable_declaration_expr(&self) -> bool { false }
	fn as_variable_declaration_expr(&self) -> crate::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not VariableDeclarationExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn if_annotation_expr(&self, action: &java::util::function::Consumer) {}
	fn if_array_access_expr(&self, action: &java::util::function::Consumer) {}
	fn if_array_creation_expr(&self, action: &java::util::function::Consumer) {}
	fn if_array_initializer_expr(&self, action: &java::util::function::Consumer) {}
	fn if_assign_expr(&self, action: &java::util::function::Consumer) {}
	fn if_binary_expr(&self, action: &java::util::function::Consumer) {}
	fn if_boolean_literal_expr(&self, action: &java::util::function::Consumer) {}
	fn if_cast_expr(&self, action: &java::util::function::Consumer) {}
	fn if_char_literal_expr(&self, action: &java::util::function::Consumer) {}
	fn if_class_expr(&self, action: &java::util::function::Consumer) {}
	fn if_conditional_expr(&self, action: &java::util::function::Consumer) {}
	fn if_double_literal_expr(&self, action: &java::util::function::Consumer) {}
	fn if_enclosed_expr(&self, action: &java::util::function::Consumer) {}
	fn if_field_access_expr(&self, action: &java::util::function::Consumer) {}
	fn if_instance_of_expr(&self, action: &java::util::function::Consumer) {}
	fn if_integer_literal_expr(&self, action: &java::util::function::Consumer) {}
	fn if_lambda_expr(&self, action: &java::util::function::Consumer) {}
	fn if_literal_expr(&self, action: &java::util::function::Consumer) {}
	fn if_literal_string_value_expr(&self, action: &java::util::function::Consumer) {}
	fn if_long_literal_expr(&self, action: &java::util::function::Consumer) {}
	fn if_marker_annotation_expr(&self, action: &java::util::function::Consumer) {}
	fn if_method_call_expr(&self, action: &java::util::function::Consumer) {}
	fn if_method_reference_expr(&self, action: &java::util::function::Consumer) {}
	fn if_name_expr(&self, action: &java::util::function::Consumer) {}
	fn if_normal_annotation_expr(&self, action: &java::util::function::Consumer) {}
	fn if_null_literal_expr(&self, action: &java::util::function::Consumer) {}
	fn if_object_creation_expr(&self, action: &java::util::function::Consumer) {}
	fn if_single_member_annotation_expr(&self, action: &java::util::function::Consumer) {}
	fn if_string_literal_expr(&self, action: &java::util::function::Consumer) {}
	fn if_super_expr(&self, action: &java::util::function::Consumer) {}
	fn if_this_expr(&self, action: &java::util::function::Consumer) {}
	fn if_type_expr(&self, action: &java::util::function::Consumer) {}
	fn if_unary_expr(&self, action: &java::util::function::Consumer) {}
	fn if_variable_declaration_expr(&self, action: &java::util::function::Consumer) {}
	/// returns the type associated with the node.
	fn calculate_resolved_type(&self) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType { self.get_symbol_resolver().calculate_type(self) }
	fn to_annotation_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_array_access_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_array_creation_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_array_initializer_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_assign_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_binary_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_boolean_literal_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_cast_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_char_literal_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_class_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_conditional_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_double_literal_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_enclosed_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_field_access_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_instance_of_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_integer_literal_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_lambda_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_literal_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_literal_string_value_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_long_literal_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_marker_annotation_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_method_call_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_method_reference_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_name_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_normal_annotation_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_null_literal_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_object_creation_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_single_member_annotation_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_string_literal_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_super_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_this_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_type_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_unary_expr(&self) -> java::util::Optional { Optional::empty() }
	fn to_variable_declaration_expr(&self) -> java::util::Optional { Optional::empty() }
	fn is_switch_expr(&self) -> bool { false }
	fn as_switch_expr(&self) -> crate::com::github::javaparser::ast::expr::switch_expr::SwitchExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not SwitchExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_switch_expr(&self) -> java::util::Optional { Optional::empty() }
	fn if_switch_expr(&self, action: &java::util::function::Consumer) {}
	fn is_text_block_literal_expr(&self) -> bool { false }
	fn as_text_block_literal_expr(&self) -> crate::com::github::javaparser::ast::expr::text_block_literal_expr::TextBlockLiteralExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not TextBlockLiteralExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_text_block_literal_expr(&self) -> java::util::Optional { Optional::empty() }
	fn if_text_block_literal_expr(&self, action: &java::util::function::Consumer) {}
	/// See https://docs.oracle.com/javase/specs/jls/se8/html/jls-15.html#jls-15.2
	/// @return true if the expression is a standalone expression
	fn is_standalone_expression(&self) -> bool { !self.is_poly_expression() }
	/// See https://docs.oracle.com/javase/specs/jls/se8/html/jls-15.html#jls-15.2
	/// @return true if the expression is a poly expression
	fn is_poly_expression(&self) -> bool { false }
	/*
	     * 6.5.6.2. Qualified Expression Names
	     * https://docs.oracle.com/javase/specs/jls/se7/html/jls-6.html#jls-6.5.6.2
	     */
	fn is_qualified(&self) -> bool { self.has_scope() }
	/*
	     * Verify if the parent node is an assignment context.
	     */
	fn appears_in_assignment_context(&self) -> bool {
		if self.get_parent_node().isPresent() && java::lang::instance_of::<Expression>(self.get_parent_node().get()) {
			return (self.get_parent_node().get() as Expression).is_assignment_context();
		}
		return false;
	}
	/*
	     * Returns true if the expression is an assignment context. Default is false.
	     * https://docs.oracle.com/javase/specs/jls/se8/html/jls-5.html#jls-5.2
	     * 5.2. Assignment Contexts: Assignment contexts allow the value of an expression to be assigned (§15.26) to a variable;...
	     */
	fn is_assignment_context(&self) -> bool { false }
	/*
	     * Verify if the parent node is an invocation context.
	     */
	fn appears_in_invocation_context(&self) -> bool {
		if self.get_parent_node().isPresent() && java::lang::instance_of::<Expression>(self.get_parent_node().get()) {
			return (self.get_parent_node().get() as Expression).is_invocation_context();
		}
		return false;
	}
	/*
	     * Returns true if the expression is an invocation context. Default is false.
	     * https://docs.oracle.com/javase/specs/jls/se8/html/jls-5.html#jls-5.3
	     * 5.3. Invocation Contexts
	     */
	fn is_invocation_context(&self) -> bool { false }
	/*
	     * returns true if the scope of this expression does not define an type argument or if the expression has not a scope (the expression is not qualified)
	     * or if there is a scope it uses <> to elide class type arguments
	     * For exemple :
	     * m()      ==> true because there is no scope
	     * a.m()    ==> true because the scope has no type arguments
	     * a<>.m()  ==> true because the type argument is elided
	     * a<T>.m() ==> false because the type argument is not elided
	     */
	fn elides_type_arguments(&self) -> bool {
		if !(self.has_scope() && java::lang::instance_of::<NodeWithTypeArguments>(self)) {
			return true;
		}
		let scope: Expression = (self as NodeWithOptionalScope).get_scope().get() as Expression;
		let nwta: NodeWithTypeArguments = self as NodeWithTypeArguments;
		return scope.elides_type_arguments() && (!nwta.get_type_arguments().isPresent() || nwta.is_using_diamond_operator());
	}
	fn is_type_pattern_expr(&self) -> bool { false }
	fn as_type_pattern_expr(&self) -> crate::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not TypePatternExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_type_pattern_expr(&self) -> java::util::Optional { Optional::empty() }
	fn if_type_pattern_expr(&self, action: &java::util::function::Consumer) {}
	fn is_component_pattern_expr(&self) -> bool { false }
	fn as_component_pattern_expr(&self) -> crate::com::github::javaparser::ast::expr::component_pattern_expr::ComponentPatternExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ComponentPatternExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_component_pattern_expr(&self) -> java::util::Optional { Optional::empty() }
	fn if_component_pattern_expr(&self, action: &java::util::function::Consumer) {}
	fn is_record_pattern_expr(&self) -> bool { false }
	fn as_record_pattern_expr(&self) -> crate::com::github::javaparser::ast::expr::record_pattern_expr::RecordPatternExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not RecordPatternExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_record_pattern_expr(&self) -> java::util::Optional { Optional::empty() }
	fn if_record_pattern_expr(&self, action: &java::util::function::Consumer) {}
	fn is_match_all_pattern_expr(&self) -> bool { false }
	fn as_match_all_pattern_expr(&self) -> crate::com::github::javaparser::ast::expr::match_all_pattern_expr::MatchAllPatternExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not MatchAllPatternExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_match_all_pattern_expr(&self) -> java::util::Optional { Optional::empty() }
	fn if_match_all_pattern_expr(&self, action: &java::util::function::Consumer) {}
	fn is_pattern_expr(&self) -> bool { false }
	fn as_pattern_expr(&self) -> crate::com::github::javaparser::ast::expr::pattern_expr::PatternExpr {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not PatternExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_pattern_expr(&self) -> java::util::Optional { Optional::empty() }
	fn if_pattern_expr(&self, action: &java::util::function::Consumer) {}
}

impl Expression {
	pub fn new() -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut self_ = Expression::new(null);
		self_
	}

	pub fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut self_ = Expression {
			base: Node::new(token_range),
		};

		self_.custom_initialization();
		self_
	}
}

impl java::lang::Cloneable for Expression {}

impl crate::com::github::javaparser::has_parent_node::HasParentNode for Expression {}

impl crate::com::github::javaparser::ast::observer::observable::Observable for Expression {}

impl crate::com::github::javaparser::ast::visitor::visitable::Visitable for Expression {}

impl crate::com::github::javaparser::ast::node_types::node_with_range::NodeWithRange for Expression {}

impl crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange for Expression {}

pub static IS_NOT_ENCLOSED_EXPR: java::util::function::Predicate = |n| !(java::lang::instance_of::<EnclosedExpr>(n));

pub static EXCLUDE_ENCLOSED_EXPR: java::util::function::Function = |expr| {
	while expr.is_enclosed_expr() {
		expr = expr.as_enclosed_expr()?.get_inner();
	}
	return expr;
};