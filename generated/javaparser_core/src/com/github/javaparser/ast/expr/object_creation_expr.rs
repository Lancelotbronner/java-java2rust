use crate::com::github::javaparser::utils::Utils::assertNotNull;
use crate::com::github::javaparser::TokenRange;
use crate::com::github::javaparser::ast::AllFieldsConstructor;
use crate::com::github::javaparser::ast::Generated;
use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::NodeList;
use crate::com::github::javaparser::ast::body::BodyDeclaration;
use crate::com::github::javaparser::ast::nodeTypes::NodeWithArguments;
use crate::com::github::javaparser::ast::nodeTypes::NodeWithOptionalScope;
use crate::com::github::javaparser::ast::nodeTypes::NodeWithType;
use crate::com::github::javaparser::ast::nodeTypes::NodeWithTypeArguments;
use crate::com::github::javaparser::ast::observer::ObservableProperty;
use crate::com::github::javaparser::ast::stmt::ExplicitConstructorInvocationStmt;
use crate::com::github::javaparser::ast::type::ClassOrInterfaceType;
use crate::com::github::javaparser::ast::type::Type;
use crate::com::github::javaparser::ast::visitor::CloneVisitor;
use crate::com::github::javaparser::ast::visitor::GenericVisitor;
use crate::com::github::javaparser::ast::visitor::VoidVisitor;
use crate::com::github::javaparser::metamodel::JavaParserMetaModel;
use crate::com::github::javaparser::metamodel::ObjectCreationExprMetaModel;
use crate::com::github::javaparser::metamodel::OptionalProperty;
use crate::com::github::javaparser::resolution::Resolvable;
use crate::com::github::javaparser::resolution::UnsolvedSymbolException;
use crate::com::github::javaparser::resolution::declarations::ResolvedConstructorDeclaration;
use java::util::Optional;
use java::util::function::Consumer;

/// A constructor call.
/// <br>In {@code new HashMap.Entry<String, Long>(15) {public String getKey() {return null;}};}
/// HashMap.Entry is the type, String and Long are type arguments, 15 is an argument, and everything in { }
/// is the anonymous class body.
/// <p/>In {@code class B { class C { public void a() { new B().new C(); } } }} the scope is {@code new B()}
/// of ObjectCreationExpr {@code new B().new C()}
/// @author Julio Vilmar Gesser
pub trait ObjectCreationExpr: com::github::javaparser::ast::expr::expression::Expression {
	fn accept<R, A>(&self, v: &com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R;
	fn accept<A>(&self, v: &com::github::javaparser::ast::visitor::void_visitor::VoidVisitor, arg: A);
	fn get_anonymous_class_body(&self) -> /* Java */ java::util::Optional /**/;
	fn add_anonymous_class_body(&mut self, body: &com::github::javaparser::ast::body::body_declaration::BodyDeclaration);
	fn get_arguments(&self) -> com::github::javaparser::ast::node_list::NodeList;
	fn get_scope(&self) -> /* Java */ java::util::Optional /**/;
	fn get_type(&self) -> com::github::javaparser::ast::type::class_or_interface_type::ClassOrInterfaceType;
	/// Sets the anonymousClassBody<br>
	/// Null means no class body<br>
	/// Empty NodeList means new ClassName(){ }
	/// @param anonymousClassBody the anonymousClassBody, can be null or empty
	/// @return this, the ObjectCreationExpr
	fn set_anonymous_class_body(&mut self, anonymous_class_body: &com::github::javaparser::ast::node_list::NodeList) -> com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr;
	fn set_arguments(&mut self, arguments: &com::github::javaparser::ast::node_list::NodeList) -> com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr;
	/// Sets the scope
	/// @param scope the scope, can be null
	/// @return this, the ObjectCreationExpr
	fn set_scope(&mut self, scope: &com::github::javaparser::ast::expr::expression::Expression) -> com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr;
	fn set_type(&mut self, type_: &com::github::javaparser::ast::type::class_or_interface_type::ClassOrInterfaceType) -> com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr;
	fn get_type_arguments(&self) -> /* Java */ java::util::Optional /**/;
	/// Sets the typeArguments
	/// @param typeArguments the typeArguments, can be null
	/// @return this, the ObjectCreationExpr
	fn set_type_arguments(&mut self, type_arguments: &com::github::javaparser::ast::node_list::NodeList) -> com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr;
	fn remove_scope(&self) -> com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr;
	/// Attempts to resolve the declaration corresponding to the invoked constructor. If successful, a
	/// {@link ResolvedConstructorDeclaration} representing the declaration of the constructor invoked by this
	/// {@code ObjectCreationExpr} is returned. Otherwise, an {@link UnsolvedSymbolException} is thrown.
	/// @return a {@link ResolvedConstructorDeclaration} representing the declaration of the invoked constructor.
	/// @throws UnsolvedSymbolException if the declaration corresponding to the object creation expression could not be
	/// resolved.
	/// @see NameExpr#resolve()
	/// @see FieldAccessExpr#resolve()
	/// @see MethodCallExpr#resolve()
	/// @see ExplicitConstructorInvocationStmt#resolve()
	fn resolve(&self) -> com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration;
}

pub struct ObjectCreationExpr {
	scope: com::github::javaparser::ast::expr::expression::Expression,
	type_: com::github::javaparser::ast::type::class_or_interface_type::ClassOrInterfaceType,
	type_arguments: com::github::javaparser::ast::node_list::NodeList,
	arguments: com::github::javaparser::ast::node_list::NodeList,
	anonymous_class_body: com::github::javaparser::ast::node_list::NodeList,
}

impl com::github::javaparser::ast::node::Node for ObjectCreationExpr {
	/// Called in every constructor for node specific code.
	/// It can't be written in the constructor itself because it will
	/// be overwritten during code generation.
	fn custom_initialization(&self)nullnull
	/*
	     * If there is a printer defined in CompilationUnit, returns it
	     * else create a new DefaultPrettyPrinter with default parameters
	     */
	fn get_printer(&self)nullnull
	/*
	     * If there is a printer defined in CompilationUnit, returns it
	     * else create a new DefaultPrettyPrinter with default parameters
	     */
	fn get_printer(&self)nullnull
	fn create_default_printer(&self)nullnull
	fn create_default_printer(&self)nullnull
	/*
	     * returns a default printer configuration
	     */
	fn get_default_printer_configuration(&self)nullnull
	/// This is a comment associated with this node.
	/// @return comment property
	fn get_comment(&self)nullnull
	/// @return the range of characters in the source code that this node covers.
	fn get_range(&self)nullnull
	/// @return the range of tokens that this node covers.
	fn get_token_range(&self)nullnull
	fn set_token_range(&mut self, token_range: null)nullnull
	/// @param range the range of characters in the source code that this node covers. null can be used to indicate that
	/// no range information is known, or that it is not of interest.
	fn set_range(&mut self, range: null)nullnull
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_comment(&mut self, comment: null)nullnull
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_line_comment(&self, comment: null)nullnull
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_block_comment(&self, comment: null)nullnull
	/// @return pretty printed source code for this node and its children.
	fn to_string(&self)nullnull
	/// @return pretty printed source code for this node and its children.
	fn to_string(&self)nullnull
	fn hash_code(&self)nullnull
	fn equals(&self, obj: null)nullnull
	fn get_parent_node(&self)nullnull
	/// Contains all nodes that have this node set as their parent.
	/// You can add and remove nodes from this list by adding or removing nodes from the fields of this node.
	/// @return all nodes that have this node as their parent.
	fn get_child_nodes(&self)nullnull
	fn add_orphan_comment(&self, comment: null)nullnull
	fn remove_orphan_comment(&self, comment: null)nullnull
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
	fn get_orphan_comments(&self)nullnull
	/// This is the list of Comment which are contained in the Node either because
	/// they are properly associated to one of its children or because they are floating
	/// around inside the Node
	/// @return all Comments within the node as a list
	fn get_all_contained_comments(&self)nullnull
	/// Assign a new parent to this node, removing it
	/// from the list of children of the previous parent, if any.
	/// @param newParentNode node to be set as parent
	fn set_parent_node(&mut self, new_parent_node: null)nullnull
	fn set_as_parent_node_of(&self, child_node: null)nullnull
	fn try_add_import_to_parent_compilation_unit(&self, clazz: null)nullnull
	/// Recursively finds all nodes of a certain type.
	/// @param clazz the type of node to find.
	/// @deprecated use {@link Node#findAll(Class)} but be aware that findAll also considers the initial node.
	fn get_child_nodes_by_type(&self, clazz: null)nullnull
	/// @deprecated use {@link Node#findAll(Class)} but be aware that findAll also considers the initial node.
	fn get_nodes_by_type(&self, clazz: null)nullnull
	/// Gets data for this node using the given key.
	/// @param <M> The type of the data.
	/// @param key The key for the data
	/// @return The data.
	/// @throws IllegalStateException if the key was not set in this node.
	/// @see Node#containsData(DataKey)
	/// @see DataKey
	fn get_data(&self, key: null)nullnull
	/// Gets data for this node using the given key or returns an {@code Optional.empty()}.
	/// @param <M> The type of the data.
	/// @param key The key for the data
	/// @return The data.
	/// @see DataKey
	fn find_data(&self, key: null)nullnull
	/// This method was added to support the clone method.
	/// @return all known data keys.
	fn get_data_keys(&self)nullnull
	/// Sets data for this node using the given key.
	/// For information on creating DataKey, see {@link DataKey}.
	/// @param <M>    The type of data
	/// @param key    The singleton key for the data
	/// @param object The data object
	/// @see DataKey
	fn set_data(&mut self, key: null, object: null)nullnull
	/// @return does this node have data for this key?
	/// @see DataKey
	fn contains_data(&self, key: null)nullnull
	/// Remove data by key.
	/// @see DataKey
	fn remove_data(&self, key: null)nullnull
	fn remove(&self, node: &com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		if self.anonymous_class_body != null {
			for i in 0..self.anonymous_class_body.size() {
				if self.anonymous_class_body.get(i) == node {
					self.anonymous_class_body.remove(i);
					return true;
				}
			}
		}
		for i in 0..self.arguments.size() {
			if self.arguments.get(i) == node {
				self.arguments.remove(i);
				return true;
			}
		}
		if self.scope != null {
			if node == self.scope {
				self.remove_scope();
				return true;
			}
		}
		if self.type_arguments != null {
			for i in 0..self.type_arguments.size() {
				if self.type_arguments.get(i) == node {
					self.type_arguments.remove(i);
					return true;
				}
			}
		}
		return super.remove(node);
	}
	fn replace(&self, node: &com::github::javaparser::ast::node::Node, replacement_node: &com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		if self.anonymous_class_body != null {
			for i in 0..self.anonymous_class_body.size() {
				if self.anonymous_class_body.get(i) == node {
					self.anonymous_class_body.set(i, replacement_node as BodyDeclaration)?;
					return true;
				}
			}
		}
		for i in 0..self.arguments.size() {
			if self.arguments.get(i) == node {
				self.arguments.set(i, replacement_node as Expression)?;
				return true;
			}
		}
		if self.scope != null {
			if node == self.scope {
				self.set_scope(replacement_node as Expression);
				return true;
			}
		}
		if node == self.type_ {
			self.set_type(replacement_node as ClassOrInterfaceType)?;
			return true;
		}
		if self.type_arguments != null {
			for i in 0..self.type_arguments.size() {
				if self.type_arguments.get(i) == node {
					self.type_arguments.set(i, replacement_node as Type)?;
					return true;
				}
			}
		}
		return super.replace(node, replacement_node);
	}
	/// Forcibly removes this node from the AST.
	/// If it cannot be removed from the parent with remove(),
	/// it will try to remove its parent instead,
	/// until it finds a node that can be removed,
	/// or no parent can be found.
	/// <p>
	/// Since everything at CompilationUnit level is removable,
	/// this method will only (silently) fail when the node is in a detached AST fragment.
	fn remove_forced(&self)nullnull
	fn get_parent_node_for_children(&self)nullnull
	fn set_as_parent_node_of(&self, child_node: null)nullnull
	fn notify_property_change(&self, property: null, old_value: null, new_value: null)nullnull
	fn unregister(&self, observer: null)nullnull
	fn register(&self, observer: null)nullnull
	fn register(&self, observer: null)nullnull
	/// Register the observer for the current node and all the contained node and nodelists, recursively.
	fn register_for_subtree(&self, observer: null)nullnull
	fn is_registered(&self, observer: null)nullnull
	fn remove(&self, node: &com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		if self.anonymous_class_body != null {
			for i in 0..self.anonymous_class_body.size() {
				if self.anonymous_class_body.get(i) == node {
					self.anonymous_class_body.remove(i);
					return true;
				}
			}
		}
		for i in 0..self.arguments.size() {
			if self.arguments.get(i) == node {
				self.arguments.remove(i);
				return true;
			}
		}
		if self.scope != null {
			if node == self.scope {
				self.remove_scope();
				return true;
			}
		}
		if self.type_arguments != null {
			for i in 0..self.type_arguments.size() {
				if self.type_arguments.get(i) == node {
					self.type_arguments.remove(i);
					return true;
				}
			}
		}
		return super.remove(node);
	}
	fn remove_comment(&self)nullnull
	fn clone(&self) -> com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr { self.accept(CloneVisitor::new(), null) as ObjectCreationExpr }
	fn get_meta_model(&self) -> com::github::javaparser::metamodel::object_creation_expr_meta_model::ObjectCreationExprMetaModel { JavaParserMetaModel::objectCreationExprMetaModel }
	/// @return whether this node was successfully parsed or not.
	/// If it was not, only the range and tokenRange fields will be valid.
	fn get_parsed(&self)nullnull
	/// Used by the parser to flag unparsable nodes.
	fn set_parsed(&mut self, parsed: null)nullnull
	fn replace(&self, node: &com::github::javaparser::ast::node::Node, replacement_node: &com::github::javaparser::ast::node::Node) -> bool {
		if node == null {
			return false;
		}
		if self.anonymous_class_body != null {
			for i in 0..self.anonymous_class_body.size() {
				if self.anonymous_class_body.get(i) == node {
					self.anonymous_class_body.set(i, replacement_node as BodyDeclaration)?;
					return true;
				}
			}
		}
		for i in 0..self.arguments.size() {
			if self.arguments.get(i) == node {
				self.arguments.set(i, replacement_node as Expression)?;
				return true;
			}
		}
		if self.scope != null {
			if node == self.scope {
				self.set_scope(replacement_node as Expression);
				return true;
			}
		}
		if node == self.type_ {
			self.set_type(replacement_node as ClassOrInterfaceType)?;
			return true;
		}
		if self.type_arguments != null {
			for i in 0..self.type_arguments.size() {
				if self.type_arguments.get(i) == node {
					self.type_arguments.set(i, replacement_node as Type)?;
					return true;
				}
			}
		}
		return super.replace(node, replacement_node);
	}
	/// Finds the root node of this AST by finding the topmost parent.
	fn find_root_node(&self)nullnull
	/// @return the containing CompilationUnit, or empty if this node is not inside a compilation unit.
	fn find_compilation_unit(&self)nullnull
	fn get_line_ending_style_or_default(&self, default_line_separator: null)nullnull
	fn get_line_ending_style(&self)nullnull
	fn get_symbol_resolver(&self)nullnull
	fn tree_iterator(&self, traversal: null)nullnull
	fn tree_iterable(&self, traversal: null)nullnull
	/// Make a stream of nodes using traversal algorithm "traversal".
	fn stream(&self, traversal: null)nullnull
	/// Make a stream of nodes using traversal algorithm "traversal".
	fn stream(&self, traversal: null)nullnull
	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	fn walk(&self, traversal: null, consumer: null)nullnull
	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	fn walk(&self, traversal: null, consumer: null)nullnull
	/// Walks the AST, calling the consumer for every node, with traversal algorithm "traversal".
	/// <br>This is the most general walk method. All other walk and findAll methods are based on this.
	fn walk(&self, traversal: null, consumer: null)nullnull
	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	fn find_all(&self, node_type: null)nullnull
	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	fn find_all(&self, node_type: null)nullnull
	/// Walks the AST with pre-order traversal, returning all nodes of type "nodeType".
	fn find_all(&self, node_type: null)nullnull
	/// Walks the AST, applying the function for every node, with traversal algorithm "traversal". If the function
	/// returns something else than null, the traversal is stopped and the function result is returned. <br>This is the
	/// most general findFirst method. All other findFirst methods are based on this.
	fn find_first(&self, traversal: null, consumer: null)nullnull
	/// Walks the AST, applying the function for every node, with traversal algorithm "traversal". If the function
	/// returns something else than null, the traversal is stopped and the function result is returned. <br>This is the
	/// most general findFirst method. All other findFirst methods are based on this.
	fn find_first(&self, traversal: null, consumer: null)nullnull
	/// Walks the AST, applying the function for every node, with traversal algorithm "traversal". If the function
	/// returns something else than null, the traversal is stopped and the function result is returned. <br>This is the
	/// most general findFirst method. All other findFirst methods are based on this.
	fn find_first(&self, traversal: null, consumer: null)nullnull
	/*
	     * Find a node by a range. The search is performed on the current node and its children.
	     */
	fn find_by_range(&self, range: null)nullnull
	/// Determines whether this node is an ancestor of the given node. A node is <i>not</i> an ancestor of itself.
	/// @param descendant the node for which to determine whether it has this node as an ancestor.
	/// @return {@code true} if this node is an ancestor of the given node, and {@code false} otherwise.
	/// @see HasParentNode#isDescendantOf(Node)
	fn is_ancestor_of(&self, descendant: null)nullnull
	/*
	     * Returns true if the node has an (optional) scope expression eg. method calls (object.method())
	     */
	fn has_scope(&self)nullnull
	/*
	     * A "phantom" node, is a node that is not really an AST node (like the fake type of variable in FieldDeclaration or an UnknownType)
	     */
	fn is_phantom(&self)nullnull
	/*
	     * A "phantom" node, is a node that is not really an AST node (like the fake type of variable in FieldDeclaration or an UnknownType)
	     */
	fn is_phantom(&self)nullnull
	/// A node contained in a phantom node is also a phantom node. We limit how many levels up we check just for performance reasons.
	fn in_phantom_node(&self, node: null, levels: null)nullnull
}

impl com::github::javaparser::ast::expr::expression::Expression for ObjectCreationExpr {
	fn is_annotation_expr(&self) -> bool { false }
	fn as_annotation_expr(&self) -> com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not AnnotationExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_array_access_expr(&self) -> bool { false }
	fn as_array_access_expr(&self) -> com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ArrayAccessExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_array_creation_expr(&self) -> bool { false }
	fn as_array_creation_expr(&self) -> com::github::javaparser::ast::expr::array_creation_expr::ArrayCreationExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ArrayCreationExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_array_initializer_expr(&self) -> bool { false }
	fn as_array_initializer_expr(&self) -> com::github::javaparser::ast::expr::array_initializer_expr::ArrayInitializerExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ArrayInitializerExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_assign_expr(&self) -> bool { false }
	fn as_assign_expr(&self) -> com::github::javaparser::ast::expr::assign_expr::AssignExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not AssignExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_binary_expr(&self) -> bool { false }
	fn as_binary_expr(&self) -> com::github::javaparser::ast::expr::binary_expr::BinaryExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not BinaryExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_boolean_literal_expr(&self) -> bool { false }
	fn as_boolean_literal_expr(&self) -> com::github::javaparser::ast::expr::boolean_literal_expr::BooleanLiteralExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not BooleanLiteralExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_cast_expr(&self) -> bool { false }
	fn as_cast_expr(&self) -> com::github::javaparser::ast::expr::cast_expr::CastExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not CastExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_char_literal_expr(&self) -> bool { false }
	fn as_char_literal_expr(&self) -> com::github::javaparser::ast::expr::char_literal_expr::CharLiteralExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not CharLiteralExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_class_expr(&self) -> bool { false }
	fn as_class_expr(&self) -> com::github::javaparser::ast::expr::class_expr::ClassExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ClassExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_conditional_expr(&self) -> bool { false }
	fn as_conditional_expr(&self) -> com::github::javaparser::ast::expr::conditional_expr::ConditionalExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ConditionalExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_double_literal_expr(&self) -> bool { false }
	fn as_double_literal_expr(&self) -> com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not DoubleLiteralExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_enclosed_expr(&self) -> bool { false }
	fn as_enclosed_expr(&self) -> com::github::javaparser::ast::expr::enclosed_expr::EnclosedExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not EnclosedExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_field_access_expr(&self) -> bool { false }
	fn as_field_access_expr(&self) -> com::github::javaparser::ast::expr::field_access_expr::FieldAccessExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not FieldAccessExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_instance_of_expr(&self) -> bool { false }
	fn as_instance_of_expr(&self) -> com::github::javaparser::ast::expr::instance_of_expr::InstanceOfExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not InstanceOfExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_integer_literal_expr(&self) -> bool { false }
	fn as_integer_literal_expr(&self) -> com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not IntegerLiteralExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_lambda_expr(&self) -> bool { false }
	fn as_lambda_expr(&self) -> com::github::javaparser::ast::expr::lambda_expr::LambdaExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not LambdaExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_literal_expr(&self) -> bool { false }
	fn as_literal_expr(&self) -> com::github::javaparser::ast::expr::literal_expr::LiteralExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not LiteralExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_literal_string_value_expr(&self) -> bool { false }
	fn as_literal_string_value_expr(&self) -> com::github::javaparser::ast::expr::literal_string_value_expr::LiteralStringValueExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not LiteralStringValueExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_long_literal_expr(&self) -> bool { false }
	fn as_long_literal_expr(&self) -> com::github::javaparser::ast::expr::long_literal_expr::LongLiteralExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not LongLiteralExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_marker_annotation_expr(&self) -> bool { false }
	fn as_marker_annotation_expr(&self) -> com::github::javaparser::ast::expr::marker_annotation_expr::MarkerAnnotationExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not MarkerAnnotationExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_method_call_expr(&self) -> bool { false }
	fn as_method_call_expr(&self) -> com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not MethodCallExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_method_reference_expr(&self) -> bool { false }
	fn as_method_reference_expr(&self) -> com::github::javaparser::ast::expr::method_reference_expr::MethodReferenceExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not MethodReferenceExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_name_expr(&self) -> bool { false }
	fn as_name_expr(&self) -> com::github::javaparser::ast::expr::name_expr::NameExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not NameExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_normal_annotation_expr(&self) -> bool { false }
	fn as_normal_annotation_expr(&self) -> com::github::javaparser::ast::expr::normal_annotation_expr::NormalAnnotationExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not NormalAnnotationExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_null_literal_expr(&self) -> bool { false }
	fn as_null_literal_expr(&self) -> com::github::javaparser::ast::expr::null_literal_expr::NullLiteralExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not NullLiteralExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_object_creation_expr(&self) -> bool { true }
	fn as_object_creation_expr(&self) -> com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr { self }
	fn is_single_member_annotation_expr(&self) -> bool { false }
	fn as_single_member_annotation_expr(&self) -> com::github::javaparser::ast::expr::single_member_annotation_expr::SingleMemberAnnotationExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not SingleMemberAnnotationExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_string_literal_expr(&self) -> bool { false }
	fn as_string_literal_expr(&self) -> com::github::javaparser::ast::expr::string_literal_expr::StringLiteralExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not StringLiteralExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_super_expr(&self) -> bool { false }
	fn as_super_expr(&self) -> com::github::javaparser::ast::expr::super_expr::SuperExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not SuperExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_this_expr(&self) -> bool { false }
	fn as_this_expr(&self) -> com::github::javaparser::ast::expr::this_expr::ThisExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ThisExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_type_expr(&self) -> bool { false }
	fn as_type_expr(&self) -> com::github::javaparser::ast::expr::type_expr::TypeExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not TypeExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_unary_expr(&self) -> bool { false }
	fn as_unary_expr(&self) -> com::github::javaparser::ast::expr::unary_expr::UnaryExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not UnaryExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_variable_declaration_expr(&self) -> bool { false }
	fn as_variable_declaration_expr(&self) -> com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not VariableDeclarationExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn if_annotation_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_array_access_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_array_creation_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_array_initializer_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_assign_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_binary_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_boolean_literal_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_cast_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_char_literal_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_class_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_conditional_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_double_literal_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_enclosed_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_field_access_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_instance_of_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_integer_literal_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_lambda_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_literal_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_literal_string_value_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_long_literal_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_marker_annotation_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_method_call_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_method_reference_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_name_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_normal_annotation_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_null_literal_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_object_creation_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) { action.accept(self) }
	fn if_single_member_annotation_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_string_literal_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_super_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_this_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_type_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_unary_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn if_variable_declaration_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	/// returns the type associated with the node.
	fn calculate_resolved_type(&self) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType { self.get_symbol_resolver().calculate_type(self) }
	fn to_annotation_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_array_access_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_array_creation_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_array_initializer_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_assign_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_binary_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_boolean_literal_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_cast_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_char_literal_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_class_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_conditional_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_double_literal_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_enclosed_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_field_access_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_instance_of_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_integer_literal_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_lambda_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_literal_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_literal_string_value_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_long_literal_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_marker_annotation_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_method_call_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_method_reference_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_name_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_normal_annotation_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_null_literal_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_object_creation_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::of(self) }
	fn to_single_member_annotation_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_string_literal_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_super_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_this_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_type_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_unary_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn to_variable_declaration_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn is_switch_expr(&self) -> bool { false }
	fn as_switch_expr(&self) -> com::github::javaparser::ast::expr::switch_expr::SwitchExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not SwitchExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_switch_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn if_switch_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn is_text_block_literal_expr(&self) -> bool { false }
	fn as_text_block_literal_expr(&self) -> com::github::javaparser::ast::expr::text_block_literal_expr::TextBlockLiteralExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not TextBlockLiteralExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_text_block_literal_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn if_text_block_literal_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	/// See https://docs.oracle.com/javase/specs/jls/se8/html/jls-15.html#jls-15.2
	/// @return true if the expression is a standalone expression
	fn is_standalone_expression(&self) -> bool { !self.is_poly_expression() }
	/*
	     * A class instance creation expression is a poly expression (§15.2) if it uses the diamond form for type
	     * arguments to the class, and it appears in an assignment context or an invocation context (§5.2, §5.3).
	     * Otherwise, it is a standalone expression.
	     */
	fn is_poly_expression(&self) -> bool { self.is_using_diamond_operator() && (self.appears_in_invocation_context() || self.appears_in_assignment_context()) }
	/*
	     * 6.5.6.2. Qualified Expression Names
	     * https://docs.oracle.com/javase/specs/jls/se7/html/jls-6.html#jls-6.5.6.2
	     */
	fn is_qualified(&self) -> bool { self.has_scope() }
	/*
	     * Verify if the parent node is an assignment context.
	     */
	fn appears_in_assignment_context(&self) -> bool {
		if self.get_parent_node().isPresent() && self.get_parent_node().get() instanceof Expression {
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
		if self.get_parent_node().isPresent() && self.get_parent_node().get() instanceof Expression {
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
		if !(self.has_scope() && self instanceof NodeWithTypeArguments) {
			return true;
		}
		let scope: Expression = (self as NodeWithOptionalScope).get_scope().get() as Expression;
		let nwta: NodeWithTypeArguments = self as NodeWithTypeArguments;
		return scope.elides_type_arguments() && (!nwta.get_type_arguments().isPresent() || nwta.is_using_diamond_operator());
	}
	fn is_type_pattern_expr(&self) -> bool { false }
	fn as_type_pattern_expr(&self) -> com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not TypePatternExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_type_pattern_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn if_type_pattern_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn is_component_pattern_expr(&self) -> bool { false }
	fn as_component_pattern_expr(&self) -> com::github::javaparser::ast::expr::component_pattern_expr::ComponentPatternExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not ComponentPatternExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_component_pattern_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn if_component_pattern_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn is_record_pattern_expr(&self) -> bool { false }
	fn as_record_pattern_expr(&self) -> com::github::javaparser::ast::expr::record_pattern_expr::RecordPatternExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not RecordPatternExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_record_pattern_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn if_record_pattern_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn is_match_all_pattern_expr(&self) -> bool { false }
	fn as_match_all_pattern_expr(&self) -> com::github::javaparser::ast::expr::match_all_pattern_expr::MatchAllPatternExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not MatchAllPatternExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_match_all_pattern_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn if_match_all_pattern_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
	fn is_pattern_expr(&self) -> bool { false }
	fn as_pattern_expr(&self) -> com::github::javaparser::ast::expr::pattern_expr::PatternExpr {
		return Err(IllegalStateException::new(&com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not PatternExpr, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_pattern_expr(&self) -> /* Java */ java::util::Optional /**/ { Optional::empty() }
	fn if_pattern_expr(&self, action: &/* Java */ java::util::function::Consumer /**/) {}
}

impl com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr for ObjectCreationExpr {
	fn accept<R, A>(&self, v: &com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn accept<R, A>(&self, v: &com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn get_anonymous_class_body(&self) -> /* Java */ java::util::Optional /**/ { Optional::ofNullable(self.anonymous_class_body) }
	fn add_anonymous_class_body(&mut self, body: &com::github::javaparser::ast::body::body_declaration::BodyDeclaration) {
		if self.anonymous_class_body == null {
			self.anonymous_class_body = NodeList::new();
		}
		self.anonymous_class_body.add(body);
	}
	fn get_arguments(&self) -> com::github::javaparser::ast::node_list::NodeList { self.arguments }
	fn get_scope(&self) -> /* Java */ java::util::Optional /**/ { Optional::ofNullable(self.scope) }
	fn get_type(&self) -> com::github::javaparser::ast::type::class_or_interface_type::ClassOrInterfaceType { self.type_ }
	/// Sets the anonymousClassBody<br>
	/// Null means no class body<br>
	/// Empty NodeList means new ClassName(){ }
	/// @param anonymousClassBody the anonymousClassBody, can be null or empty
	/// @return this, the ObjectCreationExpr
	fn set_anonymous_class_body(&mut self, anonymous_class_body: &com::github::javaparser::ast::node_list::NodeList) -> com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr {
		if anonymous_class_body == self.anonymousClassBody {
			return self;
		}
		self.notify_property_change(ObservableProperty::ANONYMOUS_CLASS_BODY, self.anonymousClassBody, anonymous_class_body);
		if self.anonymousClassBody != null {
			self.anonymousClassBody.set_parent_node(null);
		}
		self.anonymousClassBody = anonymous_class_body;
		self.set_as_parent_node_of(anonymous_class_body);
		return self;
	}
	fn set_arguments(&mut self, arguments: &com::github::javaparser::ast::node_list::NodeList) -> com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr {
		com::github::javaparser::utils::utils::Utils::assert_not_null(arguments)?;
		if arguments == self.arguments {
			return self;
		}
		self.notify_property_change(ObservableProperty::ARGUMENTS, self.arguments, arguments);
		if self.arguments != null {
			self.arguments.set_parent_node(null);
		}
		self.arguments = arguments;
		self.set_as_parent_node_of(arguments);
		return self;
	}
	/// Sets the scope
	/// @param scope the scope, can be null
	/// @return this, the ObjectCreationExpr
	fn set_scope(&mut self, scope: &com::github::javaparser::ast::expr::expression::Expression) -> com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr {
		if scope == self.scope {
			return self;
		}
		self.notify_property_change(ObservableProperty::SCOPE, self.scope, scope);
		if self.scope != null {
			self.scope.set_parent_node(null);
		}
		self.scope = scope;
		self.set_as_parent_node_of(scope);
		return self;
	}
	fn set_type(&mut self, type_: &com::github::javaparser::ast::type::class_or_interface_type::ClassOrInterfaceType) -> com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr {
		com::github::javaparser::utils::utils::Utils::assert_not_null(type_)?;
		if type_ == self.type {
			return self;
		}
		self.notify_property_change(ObservableProperty::TYPE, self.type, type_);
		if self.type != null {
			self.type.set_parent_node(null);
		}
		self.type = type_;
		self.set_as_parent_node_of(type_);
		return self;
	}
	fn get_type_arguments(&self) -> /* Java */ java::util::Optional /**/ { Optional::ofNullable(self.type_arguments) }
	/// Sets the typeArguments
	/// @param typeArguments the typeArguments, can be null
	/// @return this, the ObjectCreationExpr
	fn set_type_arguments(&mut self, type_arguments: &com::github::javaparser::ast::node_list::NodeList) -> com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr {
		if type_arguments == self.typeArguments {
			return self;
		}
		self.notify_property_change(ObservableProperty::TYPE_ARGUMENTS, self.typeArguments, type_arguments);
		if self.typeArguments != null {
			self.typeArguments.set_parent_node(null);
		}
		self.typeArguments = type_arguments;
		self.set_as_parent_node_of(type_arguments);
		return self;
	}
	fn remove_scope(&self) -> com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr { self.set_scope(null as Expression) }
	/// Attempts to resolve the declaration corresponding to the invoked constructor. If successful, a
	/// {@link ResolvedConstructorDeclaration} representing the declaration of the constructor invoked by this
	/// {@code ObjectCreationExpr} is returned. Otherwise, an {@link UnsolvedSymbolException} is thrown.
	/// @return a {@link ResolvedConstructorDeclaration} representing the declaration of the invoked constructor.
	/// @throws UnsolvedSymbolException if the declaration corresponding to the object creation expression could not be
	/// resolved.
	/// @see NameExpr#resolve()
	/// @see FieldAccessExpr#resolve()
	/// @see MethodCallExpr#resolve()
	/// @see ExplicitConstructorInvocationStmt#resolve()
	fn resolve(&self) -> com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration { self.get_symbol_resolver().resolve_declaration(self, ResolvedConstructorDeclaration.class) }
}

impl ObjectCreationExpr {
	pub fn new() -> com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr {
		this(null, null, ClassOrInterfaceType::new(), NodeList::new(), NodeList::new(), null);
	}

	pub fn new(scope: &com::github::javaparser::ast::expr::expression::Expression, type_: &com::github::javaparser::ast::type::class_or_interface_type::ClassOrInterfaceType, arguments: &com::github::javaparser::ast::node_list::NodeList) -> com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr {
		this(null, scope, type_, null, arguments, null);
	}

	pub fn new(scope: &com::github::javaparser::ast::expr::expression::Expression, type_: &com::github::javaparser::ast::type::class_or_interface_type::ClassOrInterfaceType, type_arguments: &com::github::javaparser::ast::node_list::NodeList, arguments: &com::github::javaparser::ast::node_list::NodeList, anonymous_class_body: &com::github::javaparser::ast::node_list::NodeList) -> com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr {
		this(null, scope, type_, type_arguments, arguments, anonymous_class_body);
	}

	pub fn new(token_range: &com::github::javaparser::token_range::TokenRange, scope: &com::github::javaparser::ast::expr::expression::Expression, type_: &com::github::javaparser::ast::type::class_or_interface_type::ClassOrInterfaceType, type_arguments: &com::github::javaparser::ast::node_list::NodeList, arguments: &com::github::javaparser::ast::node_list::NodeList, anonymous_class_body: &com::github::javaparser::ast::node_list::NodeList) -> com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr {
		super(token_range);
		self.set_scope(scope);
		self.set_type(type_);
		self.set_type_arguments(type_arguments);
		self.set_arguments(arguments);
		self.set_anonymous_class_body(anonymous_class_body);
		self.custom_initialization();
	}
}

impl com::github::javaparser::ast::node_types::node_with_type_arguments::NodeWithTypeArguments for ObjectCreationExpr {}

impl com::github::javaparser::ast::node_types::node_with_type::NodeWithType for ObjectCreationExpr {}

impl com::github::javaparser::ast::node_types::node_with_arguments::NodeWithArguments for ObjectCreationExpr {}

impl com::github::javaparser::ast::node_types::node_with_optional_scope::NodeWithOptionalScope for ObjectCreationExpr {}

impl com::github::javaparser::ast::node_types::node_with_traversable_scope::NodeWithTraversableScope for ObjectCreationExpr {}

impl com::github::javaparser::resolution::resolvable::Resolvable for ObjectCreationExpr {}

impl /* Java */ java::lang::Cloneable /**/ for ObjectCreationExpr {}

impl com::github::javaparser::has_parent_node::HasParentNode for ObjectCreationExpr {}

impl com::github::javaparser::ast::observer::observable::Observable for ObjectCreationExpr {}

impl com::github::javaparser::ast::visitor::visitable::Visitable for ObjectCreationExpr {}

impl com::github::javaparser::ast::node_types::node_with_range::NodeWithRange for ObjectCreationExpr {}

impl com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange for ObjectCreationExpr {}