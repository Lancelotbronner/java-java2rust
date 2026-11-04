use crate::com::github::javaparser::utils::CodeGenerationUtils::f;
use crate::com::github::javaparser::utils::Utils::assertNotNull;
use crate::com::github::javaparser::TokenRange;
use crate::com::github::javaparser::ast::AllFieldsConstructor;
use crate::com::github::javaparser::ast::Generated;
use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::observer::ObservableProperty;
use crate::com::github::javaparser::ast::visitor::CloneVisitor;
use crate::com::github::javaparser::metamodel::CommentMetaModel;
use crate::com::github::javaparser::metamodel::InternalProperty;
use crate::com::github::javaparser::metamodel::JavaParserMetaModel;
use java::util::Optional;
use java::util::function::Consumer;

/// Abstract class for all AST nodes that represent comments.
/// @author Julio Vilmar Gesser
/// @see BlockComment
/// @see LineComment
/// @see MarkdownComment
/// @see TraditionalJavadocComment
pub trait Comment: crate::com::github::javaparser::ast::node::Node {
	/// Return the text of the comment.
	/// @return text of the comment
	fn get_content(&self) -> java::lang::String;
	/// Sets the text of the comment.
	/// @param content the text of the comment to set
	fn set_content(&mut self, content: &java::lang::String) -> crate::com::github::javaparser::ast::comments::comment::Comment;
	fn is_line_comment(&self) -> bool;
	fn as_line_comment(&self) -> crate::com::github::javaparser::ast::comments::line_comment::LineComment;
	fn get_commented_node(&self) -> java::util::Optional;
	/// Sets the commentedNode
	/// @param commentedNode the commentedNode, can be null
	/// @return this, the Comment
	fn set_commented_node(&mut self, commented_node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::comments::comment::Comment;
	fn is_orphan(&self) -> bool;
	fn is_block_comment(&self) -> bool;
	fn as_block_comment(&self) -> crate::com::github::javaparser::ast::comments::block_comment::BlockComment;
	fn is_javadoc_comment(&self) -> bool;
	fn as_javadoc_comment(&self) -> crate::com::github::javaparser::ast::comments::javadoc_comment::JavadocComment;
	fn if_block_comment(&self, action: &java::util::function::Consumer);
	fn if_javadoc_comment(&self, action: &java::util::function::Consumer);
	fn if_line_comment(&self, action: &java::util::function::Consumer);
	fn to_block_comment(&self) -> java::util::Optional;
	fn to_javadoc_comment(&self) -> java::util::Optional;
	fn to_line_comment(&self) -> java::util::Optional;
	/*
	     * Header is "//" for line comment
	     */
	fn get_header(&self) -> java::lang::String;
	/*
	     *
	     */
	fn get_footer(&self) -> java::lang::String;
	/*
	     * Returns the content of the comment with header and footer
	     */
	fn as_string(&self) -> java::lang::String;
	fn is_markdown_comment(&self) -> bool;
	fn as_markdown_comment(&self) -> crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment;
	fn to_markdown_comment(&self) -> java::util::Optional;
	fn if_markdown_comment(&self, action: &java::util::function::Consumer);
	fn is_traditional_javadoc_comment(&self) -> bool;
	fn as_traditional_javadoc_comment(&self) -> crate::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment;
	fn to_traditional_javadoc_comment(&self) -> java::util::Optional;
	fn if_traditional_javadoc_comment(&self, action: &java::util::function::Consumer);
}

pub struct Comment {
	content: java::lang::String,
	commented_node: crate::com::github::javaparser::ast::node::Node,
}

impl crate::com::github::javaparser::ast::node::Node for Comment {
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
	fn set_comment(&self, comment: &crate::com::github::javaparser::ast::comments::comment::Comment) -> crate::com::github::javaparser::ast::node::Node {
		// comments on comments are not allowed, so we override setComment(Comment) here
		if comment != null {
			return Err(IllegalArgumentException::new("A comment cannot be commented."));
		}
		return super.set_comment(comment);
	}
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_line_comment(&mut self, comment: null)nullnull
	/// Use this to store additional information to this node.
	/// @param comment to be set
	fn set_block_comment(&mut self, comment: null)nullnull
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
	fn remove(&mut self) -> bool {
		if self.commentedNode != null {
			self.commentedNode.set_comment(null);
			return true;
		}
		if self.get_parent_node().isPresent() {
			return self.get_parent_node().get().remove_orphan_comment(self);
		}
		return false;
	}
	/// Try to replace this node in the parent with the supplied node.
	/// @return true if removed, or if the parent isn't set.
	/// @throws RuntimeException if it fails in an unexpected way
	fn replace(&mut self, node: null)nullnull
	/// Forcibly removes this node from the AST.
	/// If it cannot be removed from the parent with remove(),
	/// it will try to remove its parent instead,
	/// until it finds a node that can be removed,
	/// or no parent can be found.
	/// <p>
	/// Since everything at CompilationUnit level is removable,
	/// this method will only (silently) fail when the node is in a detached AST fragment.
	fn remove_forced(&mut self)nullnull
	fn get_parent_node_for_children(&self)nullnull
	fn set_as_parent_node_of(&self, child_node: null)nullnull
	fn notify_property_change(&self, property: null, old_value: null, new_value: null)nullnull
	fn unregister(&self, observer: null)nullnull
	fn register(&self, observer: null)nullnull
	fn register(&self, observer: null)nullnull
	/// Register the observer for the current node and all the contained node and nodelists, recursively.
	fn register_for_subtree(&self, observer: null)nullnull
	fn is_registered(&self, observer: null)nullnull
	fn remove(&mut self) -> bool {
		if self.commentedNode != null {
			self.commentedNode.set_comment(null);
			return true;
		}
		if self.get_parent_node().isPresent() {
			return self.get_parent_node().get().remove_orphan_comment(self);
		}
		return false;
	}
	fn remove_comment(&mut self)nullnull
	fn clone(&self) -> crate::com::github::javaparser::ast::comments::comment::Comment { self.accept(CloneVisitor::new(), null) as Comment }
	fn get_meta_model(&self) -> crate::com::github::javaparser::metamodel::comment_meta_model::CommentMetaModel { JavaParserMetaModel::commentMetaModel }
	/// @return whether this node was successfully parsed or not.
	/// If it was not, only the range and tokenRange fields will be valid.
	fn get_parsed(&self)nullnull
	/// Used by the parser to flag unparsable nodes.
	fn set_parsed(&mut self, parsed: null)nullnull
	/// Try to replace this node in the parent with the supplied node.
	/// @return true if removed, or if the parent isn't set.
	/// @throws RuntimeException if it fails in an unexpected way
	fn replace(&mut self, node: null)nullnull
	fn find_root_node(&self) -> crate::com::github::javaparser::ast::node::Node {
		// (Non-orphan) comments are not integrated into the normal AST; we need to get the commented node first.
		let mut n: Node = self.get_commented_node().orElse(self);
		while n.get_parent_node().isPresent() {
			n = n.get_parent_node().get();
		}
		return n;
	}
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

impl crate::com::github::javaparser::ast::comments::comment::Comment for Comment {
	/// Return the text of the comment.
	/// @return text of the comment
	fn get_content(&self) -> java::lang::String { self.content }
	/// Sets the text of the comment.
	/// @param content the text of the comment to set
	fn set_content(&mut self, content: &java::lang::String) -> crate::com::github::javaparser::ast::comments::comment::Comment {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(content)?;
		if content.equals(self.content) {
			return self;
		}
		self.notify_property_change(ObservableProperty::CONTENT, self.content, content);
		self.content = content;
		return self;
	}
	fn is_line_comment(&self) -> bool { false }
	fn as_line_comment(&self) -> crate::com::github::javaparser::ast::comments::line_comment::LineComment {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not LineComment, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn get_commented_node(&self) -> java::util::Optional { Optional::ofNullable(self.commentedNode) }
	/// Sets the commentedNode
	/// @param commentedNode the commentedNode, can be null
	/// @return this, the Comment
	fn set_commented_node(&mut self, commented_node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::comments::comment::Comment {
		self.notify_property_change(ObservableProperty::COMMENTED_NODE, self.commentedNode, commented_node);
		if commented_node == null {
			self.commentedNode = null;
			return self;
		}
		if commented_node == self {
			return Err(IllegalArgumentException::new());
		}
		if commented_node instanceof Comment {
			return Err(IllegalArgumentException::new());
		}
		self.commentedNode = commented_node;
		return self;
	}
	fn is_orphan(&self) -> bool { self.commentedNode == null }
	fn is_block_comment(&self) -> bool { false }
	fn as_block_comment(&self) -> crate::com::github::javaparser::ast::comments::block_comment::BlockComment {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not BlockComment, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn is_javadoc_comment(&self) -> bool { false }
	fn as_javadoc_comment(&self) -> crate::com::github::javaparser::ast::comments::javadoc_comment::JavadocComment {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not JavadocComment, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn if_block_comment(&self, action: &java::util::function::Consumer) {}
	fn if_javadoc_comment(&self, action: &java::util::function::Consumer) {}
	fn if_line_comment(&self, action: &java::util::function::Consumer) {}
	fn to_block_comment(&self) -> java::util::Optional { Optional::empty() }
	fn to_javadoc_comment(&self) -> java::util::Optional { Optional::empty() }
	fn to_line_comment(&self) -> java::util::Optional { Optional::empty() }
	/*
	     * Header is "//" for line comment
	     */
	fn get_header(&self) -> java::lang::String {}
	/*
	     *
	     */
	fn get_footer(&self) -> java::lang::String {}
	/*
	     * Returns the content of the comment with header and footer
	     */
	fn as_string(&self) -> java::lang::String { self.get_header() + self.get_content() + self.get_footer() }
	fn is_markdown_comment(&self) -> bool { false }
	fn as_markdown_comment(&self) -> crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not MarkdownComment, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_markdown_comment(&self) -> java::util::Optional { Optional::empty() }
	fn if_markdown_comment(&self, action: &java::util::function::Consumer) {}
	fn is_traditional_javadoc_comment(&self) -> bool { false }
	fn as_traditional_javadoc_comment(&self) -> crate::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not TraditionalJavadocComment, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_traditional_javadoc_comment(&self) -> java::util::Optional { Optional::empty() }
	fn if_traditional_javadoc_comment(&self, action: &java::util::function::Consumer) {}
}

impl Comment {
	pub fn new(content: &java::lang::String) -> crate::com::github::javaparser::ast::comments::comment::Comment {
		this(null, content);
	}

	pub fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange, content: &java::lang::String) -> crate::com::github::javaparser::ast::comments::comment::Comment {
		super(token_range);
		self.set_content(content);
		self.custom_initialization();
	}
}

impl java::lang::Cloneable for Comment {}

impl crate::com::github::javaparser::has_parent_node::HasParentNode for Comment {}

impl crate::com::github::javaparser::ast::observer::observable::Observable for Comment {}

impl crate::com::github::javaparser::ast::visitor::visitable::Visitable for Comment {}

impl crate::com::github::javaparser::ast::node_types::node_with_range::NodeWithRange for Comment {}

impl crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange for Comment {}