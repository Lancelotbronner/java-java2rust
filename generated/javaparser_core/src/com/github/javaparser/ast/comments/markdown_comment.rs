use crate::com::github::javaparser::TokenRange;
use crate::com::github::javaparser::ast::AllFieldsConstructor;
use crate::com::github::javaparser::ast::Generated;
use crate::com::github::javaparser::ast::visitor::CloneVisitor;
use crate::com::github::javaparser::ast::visitor::GenericVisitor;
use crate::com::github::javaparser::ast::visitor::VoidVisitor;
use crate::com::github::javaparser::metamodel::JavaParserMetaModel;
use crate::com::github::javaparser::metamodel::MarkdownCommentMetaModel;
use crate::com::github::javaparser::utils::LineSeparator;
use java::util::ArrayList;
use java::util::Arrays;
use java::util::Optional;
use java::util::function::Consumer;
use java::util::regex::Matcher;
use java::util::regex::Pattern;

/// https://openjdk.org/jeps/467 added support for markdown JavaDoc comments
/// /// That are prefixed with ///
/// /// Support `markdown` markup and references
/// /// And supports substrings not allowed in regular block comments, e.g. *_no_space_here_/
/// <p>
/// While these comments could be seen as a series of single line comments, they are functionally block comments.
/// The {@code MarkdownComment} class adds support for this, although special handling is required for the content
/// of these comments, since the header is no longer only applied to the start of the comment, but rather to the
/// start of each line.
pub trait MarkdownComment: crate::com::github::javaparser::ast::comments::javadoc_comment::JavadocComment {
	/// Returns the Markdown content of this comment as defined in <a href="https://openjdk.org/jeps/467">JEP 467</a>:
	/// <blockquote cite="https://openjdk.org/jeps/467">
	/// Because horizontal whitespace at the beginning and end of each line of Markdown text may be significant,
	/// the content of a Markdown documentation comment is determined as follows:
	/// -- Any leading whitespace and the three initial / characters are removed from each line.
	/// -- The lines are shifted left, by removing leading whitespace characters, until the non-blank line with the
	/// least leading whitespace has no remaining leading whitespace.
	/// -- Additional leading whitespace and any trailing whitespace in each line is preserved, because it may be
	/// significant. For example, whitespace at the beginning of a line may indicate an indented code block or the
	/// continuation of a list item, and whitespace at the end of a line may indicate a hard line break.
	/// </blockquote>
	fn get_markdown_content(&self) -> java::lang::String;
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R;
	fn accept<A>(&self, v: &crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor, arg: A);
}

pub struct MarkdownComment {
	content: java::lang::String,
	commented_node: crate::com::github::javaparser::ast::node::Node,
}

impl crate::com::github::javaparser::ast::node::Node for MarkdownComment {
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
	fn clone(&self) -> crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment { self.accept(CloneVisitor::new(), null) as MarkdownComment }
	fn get_meta_model(&self) -> crate::com::github::javaparser::metamodel::markdown_comment_meta_model::MarkdownCommentMetaModel { JavaParserMetaModel::markdownCommentMetaModel }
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

impl crate::com::github::javaparser::ast::comments::comment::Comment for MarkdownComment {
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
	fn is_javadoc_comment(&self) -> bool { true }
	fn as_javadoc_comment(&self) -> crate::com::github::javaparser::ast::comments::javadoc_comment::JavadocComment { self }
	fn if_block_comment(&self, action: &java::util::function::Consumer) {}
	fn if_javadoc_comment(&self, action: &java::util::function::Consumer) { action.accept(self) }
	fn if_line_comment(&self, action: &java::util::function::Consumer) {}
	fn to_block_comment(&self) -> java::util::Optional { Optional::empty() }
	fn to_javadoc_comment(&self) -> java::util::Optional { Optional::of(self) }
	fn to_line_comment(&self) -> java::util::Optional { Optional::empty() }
	/// For other comment types, the header is the character sequence that starts the comment, i.e. /* for block
	/// comments and // for line comments and the footer is the character sequence that ends the comment, i.e. * / for
	/// block comments, but empty for line comments. These comments can then be reconstructed with
	/// c.getHeader() + c.getContent() + c.getFooter().
	/// For Markdown comments, this model doesn't fit as well, since the header is now a character sequence that
	/// appears at the start of each line. For ease of use, the leading /// is now included in the comment content,
	/// returned by the getContent() method, while the getMarkdownContent() method returns the comment content with the
	/// leading /// stripped from each line.
	/// @return the empty string
	fn get_header(&self) -> java::lang::String { "" }
	/// Markdown comments are not terminated by a specific character sequence, so just use the empty string as a footer.
	/// @return the empty string
	fn get_footer(&self) -> java::lang::String { "" }
	fn as_string(&self) -> java::lang::String {
		let content: String = self.get_content();
		// Try to preserve line separators
		let line_separator: String = self.get_line_ending_style().as_raw_string();
		let lines: [String; _] = content.split(line_separator);
		let builder: StringBuilder = StringBuilder::new();
		for line in lines {
			builder.append(&self.get_header());
			builder.append(line);
			builder.append(line_separator);
		}
		return builder.toString();
	}
	fn is_markdown_comment(&self) -> bool { true }
	fn as_markdown_comment(&self) -> crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment { self }
	fn to_markdown_comment(&self) -> java::util::Optional { Optional::of(self) }
	fn if_markdown_comment(&self, action: &java::util::function::Consumer) { action.accept(self) }
	fn is_traditional_javadoc_comment(&self) -> bool { false }
	fn as_traditional_javadoc_comment(&self) -> crate::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment {
		return Err(IllegalStateException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("%s is not TraditionalJavadocComment, it is %s", self, &self.getClass().getSimpleName())));
	}
	fn to_traditional_javadoc_comment(&self) -> java::util::Optional { Optional::empty() }
	fn if_traditional_javadoc_comment(&self, action: &java::util::function::Consumer) {}
}

impl crate::com::github::javaparser::ast::comments::javadoc_comment::JavadocComment for MarkdownComment {
	fn parse(&self) -> crate::com::github::javaparser::javadoc::javadoc::Javadoc { crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_javadoc(&self.get_content(), &self.is_markdown_comment()) }
}

impl crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment for MarkdownComment {
	/// Returns the Markdown content of this comment as defined in <a href="https://openjdk.org/jeps/467">JEP 467</a>:
	/// <blockquote cite="https://openjdk.org/jeps/467">
	/// Because horizontal whitespace at the beginning and end of each line of Markdown text may be significant,
	/// the content of a Markdown documentation comment is determined as follows:
	/// -- Any leading whitespace and the three initial / characters are removed from each line.
	/// -- The lines are shifted left, by removing leading whitespace characters, until the non-blank line with the
	/// least leading whitespace has no remaining leading whitespace.
	/// -- Additional leading whitespace and any trailing whitespace in each line is preserved, because it may be
	/// significant. For example, whitespace at the beginning of a line may indicate an indented code block or the
	/// continuation of a list item, and whitespace at the end of a line may indicate a hard line break.
	/// </blockquote>
	fn get_markdown_content(&self) -> java::lang::String {
		let content: String = self.get_content();
		// Start by isolating the lines to make calculating and stripping leading whitespace easier
		let comment_lines: ArrayList<String> = ArrayList::new();
		comment_lines.addAll(&Arrays::asList(&content.split("(\r\n|\r|\n)")));
		let formatted_lines: ArrayList<String> = ArrayList::new();
		for line in comment_lines {
			// Use pattern matching to strip leading whitespace followed by /// for each of the lines.
			let matcher: Matcher = self.markdown_line_pattern.matcher(line);
			if matcher.matches() {
				formatted_lines.add(&matcher.group(1));
			} else {
				formatted_lines.add(line);
			}
		}
		// Find the length of the shortest whitespace prefix for all the lines so that this can be stripped according
		// to the Java specification. For example, treating . as whitespace in the example below, 2 spaces will be
		// stripped:
		// ///....prefix_length=4
		// ///......prefix_length=8
		// ///..prefix_length=2
		let mut shortest_whitespace_prefix: i32 = Integer::MAX_VALUE;
		for line in formatted_lines {
			for i in 0..line.length() {
				if !Character::isWhitespace(&line.charAt(i)) {
					shortest_whitespace_prefix = Math::min(shortest_whitespace_prefix, i);
					break;
				}
			}
		}
		let content_builder: StringBuilder = StringBuilder::new();
		let line_separator: LineSeparator = LineSeparator::detect(content);
		// pattern match above.
		for i in 0..formatted_lines.size() {
			let line: String = formatted_lines.get(i);
			if line.trim().isEmpty() {
				content_builder.append(line);
			} else {
				content_builder.append(&line.substring(shortest_whitespace_prefix));
			}
			if i != formatted_lines.size() - 1 {
				content_builder.append(&line_separator.as_raw_string());
			}
		}
		return content_builder.toString();
	}
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R { v.visit(self, arg) }
}

impl MarkdownComment {
	pub fn new() -> crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment {
		this(null, "empty");
	}

	pub fn new(content: &java::lang::String) -> crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment {
		this(null, content);
	}

	pub fn new(token_range: &crate::com::github::javaparser::token_range::TokenRange, content: &java::lang::String) -> crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment {
		super(token_range, content);
		self.custom_initialization();
	}
}

impl java::lang::Cloneable for MarkdownComment {}

impl crate::com::github::javaparser::has_parent_node::HasParentNode for MarkdownComment {}

impl crate::com::github::javaparser::ast::observer::observable::Observable for MarkdownComment {}

impl crate::com::github::javaparser::ast::visitor::visitable::Visitable for MarkdownComment {}

impl crate::com::github::javaparser::ast::node_types::node_with_range::NodeWithRange for MarkdownComment {}

impl crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange for MarkdownComment {}

static markdownLinePattern: java::util::regex::Pattern = Pattern::compile("^\\s*///(.*)$");