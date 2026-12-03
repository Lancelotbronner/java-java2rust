use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use java::util::Collections::unmodifiableList;
use java::util::stream::Collectors::toList;
use crate::com::github::javaparser::token_range::TokenRange;
use crate::com::github::javaparser::ast;
use crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr;
use crate::com::github::javaparser::ast::expr::simple_name::SimpleName;
use crate::com::github::javaparser::ast::node_types::node_with_implements::NodeWithImplements;
use crate::com::github::javaparser::ast::node_types::node_with_parameters::NodeWithParameters;
use crate::com::github::javaparser::ast::node_types::node_with_type_parameters::NodeWithTypeParameters;
use crate::com::github::javaparser::ast::node_types::modifiers::node_with_final_modifier::NodeWithFinalModifier;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use crate::com::github::javaparser::ast::stmt::local_record_declaration_stmt::LocalRecordDeclarationStmt;
use crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter;
use crate::com::github::javaparser::ast::visitor::clone_visitor::CloneVisitor;
use crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor;
use crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor;
use crate::com::github::javaparser::metamodel::java_parser_meta_model::JavaParserMetaModel;
use crate::com::github::javaparser::metamodel::optional_property::OptionalProperty;
use crate::com::github::javaparser::metamodel::record_declaration_meta_model::RecordDeclarationMetaModel;
use crate::com::github::javaparser::resolution::resolvable::Resolvable;
use crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use java::util::List;
use java::util::Optional;
use java::util::function::Consumer;

/// <h1>The record declaration</h1>
/// <strong>WARNING: This implementation is subject to change.</strong>
/// <h2>Java 1.0 to 13</h2>
/// Not available.
/// <br>
/// <h2>Java 14 (preview), Java 15 (2nd preview), Java 16</h2>
/// <p>
/// A definition of a record.<br>
/// {@code record X(...) { ... }}
/// </p><p>
/// Note that the syntax of records is substantively different to standard classes/interfaces/enums. Specifically, note
/// that record header contains the component declarations - where a "component" is defined as a non-static field.
/// </p><p>
/// This is in contrast to "normal" classes, where fields declarations are within the class body (optionally  then
/// initialised
/// within a constructor.
/// </p><p>
/// Also note that the constructor for records does not accept any parameters.
/// </p>
/// <p>
/// Consider this example from https://openjdk.java.net/jeps/359
/// <pre>{@code
/// record Range(int lo, int hi) {
/// public Range {
/// if (lo > hi)
/// throw new IllegalArgumentException(String.format("(%d,%d)",lo,hi));
/// }
/// }
/// }</pre>
/// </p><p>
/// To access these non-static field declarations, use {@link RecordDeclaration#getParameters()}
/// </p>
/// @author Roger Howell
/// @see <a href="https://openjdk.java.net/jeps/359">https://openjdk.java.net/jeps/395</a>
/// @see <a href="https://docs.oracle.com/javase/specs/jls/se16/html/jls-8.html#jls-8.10">JLS 8.10 - Record Classes</a>
/// @since 3.22.0
pub trait RecordDeclaration: crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration {
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R;
	fn accept<A>(&self, v: &crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor, arg: A);
	fn get_implemented_types(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	fn get_type_parameters(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	fn set_implemented_types(&mut self, implemented_types: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration;
	fn set_type_parameters(&mut self, type_parameters: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration;
	// TODO document and remove duplication between here and com.github.javaparser.ast.body.ClassOrInterfaceDeclaration
	/// @return is this class's parent a LocalRecordDeclarationStmt ?
	fn is_local_record_declaration(&self) -> bool;
	/// Type declarations do not normally have parameters - e.g. {@code class X {}} and {@code enum X {}}.
	/// Records are different, where the record declaration can include parameters e.g. {@code record X(int a) {}}.
	/// Additionally, note that the constructor for a record does not allow the declaration of parameters.
	/// See the JEP for details.
	/// @see <a href="https://openjdk.java.net/jeps/359">https://openjdk.java.net/jeps/359</a>
	fn get_parameters(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	fn set_parameters(&mut self, parameters: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration;
	fn get_receiver_parameter(&self) -> java::util::Optional;
	fn set_receiver_parameter(&mut self, receiver_parameter: &crate::com::github::javaparser::ast::body::receiver_parameter::ReceiverParameter) -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration;
	fn remove_receiver_parameter(&mut self) -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration;
	/// Records are implicitly final, even without the explicit modifier.
	/// https://openjdk.java.net/jeps/359#Restrictions-on-records
	/// If wanting to find out if the keyword {@code final} is explicitly added to this parameter,
	/// you should use {@code node.hasModifier(Modifier.Keyword.FINAL)}
	/// @return always true -- Records are always implicitly final, therefore can never not be final.
	fn is_final(&self) -> bool;
	/// Record components are implicitly static when nested (i.e. when the parent isn't a compilation unit).
	/// https://openjdk.java.net/jeps/359#Restrictions-on-records
	/// @return True if the record declaration is nested, otherwise use the default method implementation.
	fn is_static(&self) -> bool;
	/// @return Only the "compact" constructors within this record,
	/// not "normal" constructors (which are obtainable via {@link #getConstructors()}).
	fn get_compact_constructors(&self) -> java::util::List;
}

pub struct RecordDeclaration {
	base: crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration,
	type_parameters: crate::com::github::javaparser::ast::node_list::NodeList,
	implemented_types: crate::com::github::javaparser::ast::node_list::NodeList,
	receiver_parameter: crate::com::github::javaparser::ast::body::receiver_parameter::ReceiverParameter,
	parameters: crate::com::github::javaparser::ast::node_list::NodeList,
}

impl crate::com::github::javaparser::ast::node::Node for RecordDeclaration {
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
	fn get_comment(&self) -> java::util::Optional { Optional::ofNullable(self.base.base.base.comment) }
	/// @return the range of characters in the source code that this node covers.
	fn get_range(&self) -> java::util::Optional { Optional::ofNullable(self.base.base.base.range) }
	/// @return the range of tokens that this node covers.
	fn get_token_range(&self) -> java::util::Optional { Optional::ofNullable(self.base.base.base.token_range) }
	fn set_token_range(&mut self, token_range: &crate::com::github::javaparser::token_range::TokenRange) -> crate::com::github::javaparser::ast::node::Node {
		self.base.base.base.tokenRange = token_range;
		if token_range == null || !(token_range.get_begin().has_range() && token_range.get_end().has_range()) {
			self.base.base.base.range = null;
		} else {
			self.base.base.base.range = Range::new(token_range.get_begin().get_range().get().begin, token_range.get_end().get_range().get().end);
		}
		return self;
	}
	/// @param range the range of characters in the source code that this node covers. null can be used to indicate that
	/// no range information is known, or that it is not of interest.
	fn set_range(&mut self, range: &crate::com::github::javaparser::range::Range) -> crate::com::github::javaparser::ast::node::Node {
		if self.base.base.base.range == range {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Range, self.base.base.base.range, range);
		self.base.base.base.range = range;
		return self;
	}
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_comment(&mut self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) -> crate::com::github::javaparser::ast::node::Node {
		if self.base.base.base.comment == comment {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, self.base.base.base.comment, comment);
		if self.base.base.base.comment != null {
			self.base.base.base.comment.set_commented_node(null)?;
		}
		self.base.base.base.comment = comment;
		if comment != null {
			self.base.base.base.comment.set_commented_node(self)?;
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
	fn get_parent_node(&self) -> java::util::Optional { Optional::ofNullable(self.base.base.base.parent_node) }
	/// Contains all nodes that have this node set as their parent.
	/// You can add and remove nodes from this list by adding or removing nodes from the fields of this node.
	/// @return all nodes that have this node as their parent.
	fn get_child_nodes(&self) -> java::util::List { java::util::Collections::unmodifiableList(self.base.base.base.child_nodes) }
	fn add_orphan_comment(&self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) {
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, null, comment);
		self.base.base.base.orphan_comments.add(comment);
		comment.set_parent_node(self);
	}
	fn remove_orphan_comment(&self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) -> bool {
		let removed: bool = self.base.base.base.orphan_comments.remove(comment);
		if removed {
			self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Comment, comment, null);
			comment.set_parent_node(null);
			self.base.base.base.orphan_comments.trimToSize();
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
	fn get_orphan_comments(&self) -> java::util::List { java::util::Collections::unmodifiableList(self.base.base.base.orphan_comments) }
	/// This is the list of Comment which are contained in the Node either because
	/// they are properly associated to one of its children or because they are floating
	/// around inside the Node
	/// @return all Comments within the node as a list
	fn get_all_contained_comments(&self) -> java::util::List {
		let comments: List = LinkedList::new(self.base.base.base.orphan_comments);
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
		if new_parent_node == self.base.base.base.parent_node {
			return self;
		}
		self.base.base.base.observers.forEach(|o| o.parent_change(self, self.base.base.base.parent_node, new_parent_node));
		// remove from old parent, if any
		if self.base.base.base.parent_node != null {
			/* final */ let parent_child_nodes: ArrayList = self.base.base.base.parent_node.childNodes;
			for i in 0..parent_child_nodes.size() {
				if parent_child_nodes.get(i) == self {
					parent_child_nodes.remove(i);
				}
			}
			parent_child_nodes.trimToSize();
		}
		self.base.base.base.parent_node = new_parent_node;
		// add to new parent, if any
		if self.base.base.base.parent_node != null {
			self.base.base.base.parent_node.childNodes.add(self);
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
		if self.base.base.base.data == null {
			return Err(IllegalStateException::new("No data of this type found. Use containsData to check for this first."));
		}
		let value: M = self.base.base.base.data.get(key) as M;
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
		if self.base.base.base.data == null {
			return java::util::Collections::emptySet();
		}
		return self.base.base.base.data.keySet();
	}
	/// Sets data for this node using the given key.
	/// For information on creating DataKey, see {@link DataKey}.
	/// @param <M>    The type of data
	/// @param key    The singleton key for the data
	/// @param object The data object
	/// @see DataKey
	fn set_data<M>(&mut self, key: &crate::com::github::javaparser::ast::data_key::DataKey, object: M) {
		if self.base.base.base.data == null {
			self.base.base.base.data = IdentityHashMap::new();
		}
		self.base.base.base.data.put(key, object);
	}
	/// @return does this node have data for this key?
	/// @see DataKey
	fn contains_data(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) -> bool {
		if self.base.base.base.data == null {
			return false;
		}
		return self.base.base.base.data.containsKey(key);
	}
	/// Remove data by key.
	/// @see DataKey
	fn remove_data(&self, key: &crate::com::github::javaparser::ast::data_key::DataKey) {
		if self.base.base.base.data != null {
			self.base.base.base.data.remove(key);
		}
	}
	fn remove(&mut self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.implemented_types.size() {
			if self.implemented_types.get(i) == node {
				self.implemented_types.remove(i);
				return true;
			}
		}
		for i in 0..self.parameters.size() {
			if self.parameters.get(i) == node {
				self.parameters.remove(i);
				return true;
			}
		}
		if self.receiver_parameter != null {
			if node == self.receiver_parameter {
				self.remove_receiver_parameter();
				return true;
			}
		}
		for i in 0..self.type_parameters.size() {
			if self.type_parameters.get(i) == node {
				self.type_parameters.remove(i);
				return true;
			}
		}
		return self.base.remove(node);
	}
	fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node, replacement_node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.implemented_types.size() {
			if self.implemented_types.get(i) == node {
				self.implemented_types.set(i, replacement_node as ClassOrInterfaceType)?;
				return true;
			}
		}
		for i in 0..self.parameters.size() {
			if self.parameters.get(i) == node {
				self.parameters.set(i, replacement_node as Parameter)?;
				return true;
			}
		}
		if self.receiver_parameter != null {
			if node == self.receiver_parameter {
				self.set_receiver_parameter(replacement_node as ReceiverParameter);
				return true;
			}
		}
		for i in 0..self.type_parameters.size() {
			if self.type_parameters.get(i) == node {
				self.type_parameters.set(i, replacement_node as TypeParameter)?;
				return true;
			}
		}
		return self.base.replace(node, replacement_node);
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
	fn notify_property_change<P>(&self, property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, old_value: P, new_value: P) { self.base.base.base.observers.forEach(|o| o.property_change(self, property, old_value, new_value)) }
	fn unregister(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		self.base.base.base.observers.remove(observer);
		self.base.base.base.observers.trimToSize();
	}
	fn register(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		// In this case we use a List instead of Set to save on memory space.
		if !self.base.base.base.observers.contains(observer) {
			self.base.base.base.observers.add(observer);
		}
	}
	fn register(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		// In this case we use a List instead of Set to save on memory space.
		if !self.base.base.base.observers.contains(observer) {
			self.base.base.base.observers.add(observer);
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
	fn is_registered(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) -> bool { self.base.base.base.observers.contains(observer) }
	fn remove(&mut self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.implemented_types.size() {
			if self.implemented_types.get(i) == node {
				self.implemented_types.remove(i);
				return true;
			}
		}
		for i in 0..self.parameters.size() {
			if self.parameters.get(i) == node {
				self.parameters.remove(i);
				return true;
			}
		}
		if self.receiver_parameter != null {
			if node == self.receiver_parameter {
				self.remove_receiver_parameter();
				return true;
			}
		}
		for i in 0..self.type_parameters.size() {
			if self.type_parameters.get(i) == node {
				self.type_parameters.remove(i);
				return true;
			}
		}
		return self.base.remove(node);
	}
	fn remove_comment(&mut self) -> crate::com::github::javaparser::ast::node::Node { self.set_comment(null as Comment)? }
	fn clone(&self) -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration { self.accept(CloneVisitor::new(), null) as RecordDeclaration }
	fn get_meta_model(&self) -> crate::com::github::javaparser::metamodel::record_declaration_meta_model::RecordDeclarationMetaModel { crate::com::github::javaparser::metamodel::java_parser_meta_model::recordDeclarationMetaModel }
	/// @return whether this node was successfully parsed or not.
	/// If it was not, only the range and tokenRange fields will be valid.
	fn get_parsed(&self) -> crate::com::github::javaparser::ast::node::Parsedness { self.base.base.base.parsed }
	/// Used by the parser to flag unparsable nodes.
	fn set_parsed(&mut self, parsed: &crate::com::github::javaparser::ast::node::Parsedness) -> crate::com::github::javaparser::ast::node::Node {
		self.base.base.base.parsed = parsed;
		return self;
	}
	fn replace(&mut self, node: &crate::com::github::javaparser::ast::node::Node, replacement_node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		for i in 0..self.implemented_types.size() {
			if self.implemented_types.get(i) == node {
				self.implemented_types.set(i, replacement_node as ClassOrInterfaceType)?;
				return true;
			}
		}
		for i in 0..self.parameters.size() {
			if self.parameters.get(i) == node {
				self.parameters.set(i, replacement_node as Parameter)?;
				return true;
			}
		}
		if self.receiver_parameter != null {
			if node == self.receiver_parameter {
				self.set_receiver_parameter(replacement_node as ReceiverParameter);
				return true;
			}
		}
		for i in 0..self.type_parameters.size() {
			if self.type_parameters.get(i) == node {
				self.type_parameters.set(i, replacement_node as TypeParameter)?;
				return true;
			}
		}
		return self.base.replace(node, replacement_node);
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

impl crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration for RecordDeclaration {
	fn get_annotations(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { self.base.base.annotations }
	fn set_annotations(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> T {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(annotations)?;
		if annotations == self.base.base.annotations {
			return self as T;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Annotations, self.base.base.annotations, annotations);
		if self.base.base.annotations != null {
			self.base.base.annotations.set_parent_node(null);
		}
		self.base.base.annotations = annotations;
		self.set_as_parent_node_of(annotations);
		return self as T;
	}
	fn is_annotation_declaration(&self) -> bool { false }
	fn as_annotation_declaration(&self) -> crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not AnnotationDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_annotation_member_declaration(&self) -> bool { false }
	fn as_annotation_member_declaration(&self) -> crate::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not AnnotationMemberDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_callable_declaration(&self) -> bool { false }
	fn as_callable_declaration(&self) -> crate::com::github::javaparser::ast::body::callable_declaration::CallableDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not CallableDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_class_or_interface_declaration(&self) -> bool { false }
	fn as_class_or_interface_declaration(&self) -> crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ClassOrInterfaceDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_constructor_declaration(&self) -> bool { false }
	fn as_constructor_declaration(&self) -> crate::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ConstructorDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_compact_constructor_declaration(&self) -> bool { false }
	fn as_compact_constructor_declaration(&self) -> crate::com::github::javaparser::ast::body::compact_constructor_declaration::CompactConstructorDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not CompactConstructorDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_enum_constant_declaration(&self) -> bool { false }
	fn as_enum_constant_declaration(&self) -> crate::com::github::javaparser::ast::body::enum_constant_declaration::EnumConstantDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not EnumConstantDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_enum_declaration(&self) -> bool { false }
	fn as_enum_declaration(&self) -> crate::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not EnumDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_field_declaration(&self) -> bool { false }
	fn as_field_declaration(&self) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not FieldDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_initializer_declaration(&self) -> bool { false }
	fn as_initializer_declaration(&self) -> crate::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not InitializerDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_method_declaration(&self) -> bool { false }
	fn as_method_declaration(&self) -> crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not MethodDeclaration, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_type_declaration(&self) -> bool { true }
	fn as_type_declaration(&self) -> crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration { self }
	fn if_annotation_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_annotation_member_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_callable_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_class_or_interface_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_constructor_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_enum_constant_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_enum_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_field_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_initializer_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_method_declaration(&self, action: &java::util::function::Consumer) {}
	fn if_type_declaration(&self, action: &java::util::function::Consumer) { action.accept(self) }
	fn if_record_declaration(&self, action: &java::util::function::Consumer) { action.accept(self) }
	fn if_compact_constructor_declaration(&self, action: &java::util::function::Consumer) {}
	fn to_annotation_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_annotation_member_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_callable_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_class_or_interface_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_constructor_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_enum_constant_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_enum_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_field_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_initializer_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_method_declaration(&self) -> java::util::Optional { Optional::empty() }
	fn to_type_declaration(&self) -> java::util::Optional { Optional::of(self) }
	fn is_record_declaration(&self) -> bool { true }
	fn as_record_declaration(&self) -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration { self }
	fn to_record_declaration(&self) -> java::util::Optional { Optional::of(self) }
	fn to_compact_constructor_declaration(&self) -> java::util::Optional { Optional::empty() }
}

impl crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration for RecordDeclaration {
	/// Adds the given declaration to the specified type.
	/// @param decl member declaration
	fn add_member(&self, decl: &crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration) -> T {
		let members: NodeList<BodyDeclaration<?>> = self.get_members();
		members.add(decl);
		return self as T;
	}
	fn get_members(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { self.base.members }
	/// Return the modifiers of this type declaration.
	/// @return modifiers
	/// @see Modifier
	fn get_modifiers(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { self.base.modifiers }
	fn set_members(&mut self, members: &crate::com::github::javaparser::ast::node_list::NodeList) -> T {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(members)?;
		if members == self.base.members {
			return self as T;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Members, self.base.members, members);
		if self.base.members != null {
			self.base.members.set_parent_node(null);
		}
		self.base.members = members;
		self.set_as_parent_node_of(members);
		return self as T;
	}
	fn set_modifiers(&mut self, modifiers: &crate::com::github::javaparser::ast::node_list::NodeList) -> T {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(modifiers)?;
		if modifiers == self.base.modifiers {
			return self as T;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Modifiers, self.base.modifiers, modifiers);
		if self.base.modifiers != null {
			self.base.modifiers.set_parent_node(null);
		}
		self.base.modifiers = modifiers;
		self.set_as_parent_node_of(modifiers);
		return self as T;
	}
	fn set_name(&mut self, name: &crate::com::github::javaparser::ast::expr::simple_name::SimpleName) -> T {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(name)?;
		if name == self.base.name {
			return self as T;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Name, self.base.name, name);
		if self.base.name != null {
			self.base.name.set_parent_node(null);
		}
		self.base.name = name;
		self.set_as_parent_node_of(name);
		return self as T;
	}
	fn get_name(&self) -> crate::com::github::javaparser::ast::expr::simple_name::SimpleName { self.base.name }
	/// @return is this type's parent a CompilationUnit?
	fn is_top_level_type(&self) -> bool { self.get_parent_node().map(|p| java::lang::instance_of::<CompilationUnit>(p)).orElse(false) }
	/// @return methods or constructors whose signatures match the passed signature.
	fn get_callables_with_signature(&self, signature: &crate::com::github::javaparser::ast::body::callable_declaration::Signature) -> java::util::List { self.get_members().stream().filter(|m| java::lang::instance_of::<CallableDeclaration>(m)).map(|m| (m as CallableDeclaration<?>)).filter(|m| m.get_signature().equals(signature)).collect(&java::util::stream::Collectors::toList()) }
	// TODO document and remove duplication between here and com.github.javaparser.ast.body.ClassOrInterfaceDeclaration
	fn get_fully_qualified_name(&self) -> java::util::Optional {
		if self.is_local_record_declaration() {
			return Optional::empty();
		}
		return self.base.get_fully_qualified_name();
	}
	/// @return is this type's parent a TypeDeclaration?
	/// NOTE: many people are confused over terminology. Refer to https://docs.oracle.com/javase/tutorial/java/javaOO/nested.html .
	fn is_nested_type(&self) -> bool { self.get_parent_node().map(|p| java::lang::instance_of::<TypeDeclaration>(p)).orElse(false) }
	fn resolve(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration { self.get_symbol_resolver().resolve_declaration(self, java::lang::class_of::<ResolvedReferenceTypeDeclaration>()) }
}

impl crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration for RecordDeclaration {
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn get_implemented_types(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { self.implemented_types }
	fn get_type_parameters(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { self.type_parameters }
	fn set_implemented_types(&mut self, implemented_types: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(implemented_types)?;
		if implemented_types == self.implementedTypes {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::ImplementedTypes, self.implementedTypes, implemented_types);
		if self.implementedTypes != null {
			self.implementedTypes.set_parent_node(null);
		}
		self.implementedTypes = implemented_types;
		self.set_as_parent_node_of(implemented_types);
		return self;
	}
	fn set_type_parameters(&mut self, type_parameters: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(type_parameters)?;
		if type_parameters == self.typeParameters {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::TypeParameters, self.typeParameters, type_parameters);
		if self.typeParameters != null {
			self.typeParameters.set_parent_node(null);
		}
		self.typeParameters = type_parameters;
		self.set_as_parent_node_of(type_parameters);
		return self;
	}
	// TODO document and remove duplication between here and com.github.javaparser.ast.body.ClassOrInterfaceDeclaration
	/// @return is this class's parent a LocalRecordDeclarationStmt ?
	fn is_local_record_declaration(&self) -> bool { self.get_parent_node().map(|p| java::lang::instance_of::<LocalRecordDeclarationStmt>(p)).orElse(false) }
	/// Type declarations do not normally have parameters - e.g. {@code class X {}} and {@code enum X {}}.
	/// Records are different, where the record declaration can include parameters e.g. {@code record X(int a) {}}.
	/// Additionally, note that the constructor for a record does not allow the declaration of parameters.
	/// See the JEP for details.
	/// @see <a href="https://openjdk.java.net/jeps/359">https://openjdk.java.net/jeps/359</a>
	fn get_parameters(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { self.parameters }
	fn set_parameters(&mut self, parameters: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(parameters)?;
		if parameters == self.parameters {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::Parameters, self.parameters, parameters);
		if self.parameters != null {
			self.parameters.set_parent_node(null);
		}
		self.parameters = parameters;
		self.set_as_parent_node_of(parameters);
		return self;
	}
	fn get_receiver_parameter(&self) -> java::util::Optional { Optional::ofNullable(self.receiver_parameter) }
	fn set_receiver_parameter(&mut self, receiver_parameter: &crate::com::github::javaparser::ast::body::receiver_parameter::ReceiverParameter) -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration {
		if receiver_parameter == self.receiverParameter {
			return self;
		}
		self.notify_property_change(crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty::ReceiverParameter, self.receiverParameter, receiver_parameter);
		if self.receiverParameter != null {
			self.receiverParameter.set_parent_node(null);
		}
		self.receiverParameter = receiver_parameter;
		self.set_as_parent_node_of(receiver_parameter);
		return self;
	}
	fn remove_receiver_parameter(&mut self) -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration { self.set_receiver_parameter(null as ReceiverParameter) }
	/// Records are implicitly final, even without the explicit modifier.
	/// https://openjdk.java.net/jeps/359#Restrictions-on-records
	/// If wanting to find out if the keyword {@code final} is explicitly added to this parameter,
	/// you should use {@code node.hasModifier(Modifier.Keyword.FINAL)}
	/// @return always true -- Records are always implicitly final, therefore can never not be final.
	fn is_final(&self) -> bool { true }
	/// Record components are implicitly static when nested (i.e. when the parent isn't a compilation unit).
	/// https://openjdk.java.net/jeps/359#Restrictions-on-records
	/// @return True if the record declaration is nested, otherwise use the default method implementation.
	fn is_static(&self) -> bool {
		if self.get_parent_node().isPresent() {
			let parent_node: Node = self.get_parent_node().get();
			if !(java::lang::instance_of::<CompilationUnit>(parent_node)) {
				return true;
			}
		}
		// Otherwise use the default method.
		return self.base.is_static();
	}
	/// @return Only the "compact" constructors within this record,
	/// not "normal" constructors (which are obtainable via {@link #getConstructors()}).
	fn get_compact_constructors(&self) -> java::util::List { java::util::Collections::unmodifiableList(&self.get_members().stream().filter(|m| java::lang::instance_of::<CompactConstructorDeclaration>(m)).map(|m| m as CompactConstructorDeclaration).collect(&java::util::stream::Collectors::toList())) }
}

impl RecordDeclaration {
	pub fn new() -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration {
		let mut self_ = RecordDeclaration::new(null, NodeList::new(), NodeList::new(), SimpleName::new(), NodeList::new(), NodeList::new(), NodeList::new(), NodeList::new(), null);
		self_
	}

	pub fn new(modifiers: &crate::com::github::javaparser::ast::node_list::NodeList, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration {
		let mut self_ = RecordDeclaration::new(null, modifiers, NodeList::new(), SimpleName::new(name), NodeList::new(), NodeList::new(), NodeList::new(), NodeList::new(), null);
		self_
	}

	pub fn new(modifiers: &crate::com::github::javaparser::ast::node_list::NodeList, annotations: &crate::com::github::javaparser::ast::node_list::NodeList, name: &crate::com::github::javaparser::ast::expr::simple_name::SimpleName, parameters: &crate::com::github::javaparser::ast::node_list::NodeList, type_parameters: &crate::com::github::javaparser::ast::node_list::NodeList, implemented_types: &crate::com::github::javaparser::ast::node_list::NodeList, members: &crate::com::github::javaparser::ast::node_list::NodeList, receiver_parameter: &crate::com::github::javaparser::ast::body::receiver_parameter::ReceiverParameter) -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration {
		let mut self_ = RecordDeclaration::new(null, modifiers, annotations, name, parameters, type_parameters, implemented_types, members, receiver_parameter);
		self_
	}

	pub fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange, modifiers: &crate::com::github::javaparser::ast::node_list::NodeList, annotations: &crate::com::github::javaparser::ast::node_list::NodeList, name: &crate::com::github::javaparser::ast::expr::simple_name::SimpleName, parameters: &crate::com::github::javaparser::ast::node_list::NodeList, type_parameters: &crate::com::github::javaparser::ast::node_list::NodeList, implemented_types: &crate::com::github::javaparser::ast::node_list::NodeList, members: &crate::com::github::javaparser::ast::node_list::NodeList, receiver_parameter: &crate::com::github::javaparser::ast::body::receiver_parameter::ReceiverParameter) -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration {
		let mut self_ = RecordDeclaration {
			base: TypeDeclaration::new(token_range, modifiers, annotations, name, members),
			type_parameters: null,
			implemented_types: null,
			receiver_parameter: null,
			parameters: null,
		};

		self_.set_parameters(parameters);
		self_.set_type_parameters(type_parameters);
		self_.set_implemented_types(implemented_types);
		self_.set_receiver_parameter(receiver_parameter);
		self_.custom_initialization();
		self_
	}
}

impl crate::com::github::javaparser::ast::node_types::node_with_parameters::NodeWithParameters for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_implements::NodeWithImplements for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_type_parameters::NodeWithTypeParameters for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_final_modifier::NodeWithFinalModifier for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for RecordDeclaration {}

impl crate::com::github::javaparser::resolution::resolvable::Resolvable for RecordDeclaration {}

impl java::lang::Cloneable for RecordDeclaration {}

impl crate::com::github::javaparser::has_parent_node::HasParentNode for RecordDeclaration {}

impl crate::com::github::javaparser::ast::observer::observable::Observable for RecordDeclaration {}

impl crate::com::github::javaparser::ast::visitor::visitable::Visitable for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_range::NodeWithRange for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_annotations::NodeWithAnnotations for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_simple_name::NodeWithSimpleName for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_javadoc::NodeWithJavadoc for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_members::NodeWithMembers for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_simple_name::NodeWithSimpleName for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_access_modifiers::NodeWithAccessModifiers for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_public_modifier::NodeWithPublicModifier for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_private_modifier::NodeWithPrivateModifier for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_protected_modifier::NodeWithProtectedModifier for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_static_modifier::NodeWithStaticModifier for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::modifiers::node_with_strictfp_modifier::NodeWithStrictfpModifier for RecordDeclaration {}

impl crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers for RecordDeclaration {}