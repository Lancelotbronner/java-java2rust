use crate::com::github::javaparser::ast::comments::comments_collection::CommentsCollection;
use crate::com::github::javaparser::utils::line_separator::LineSeparator;
use java::nio::file::Path;
use java::util::List;
use java::util::Optional;
use java::util::function::Consumer;

/// The results given when parsing with an instance of JavaParser.
pub struct ParseResult<T> {
	result: T,
	problems: java::util::List,
	comments_collection: crate::com::github::javaparser::ast::comments::comments_collection::CommentsCollection,
	source_path: java::nio::file::Path,
}

impl<T> ParseResult {
	pub fn new(result: T, problems: &java::util::List, comments_collection: &crate::com::github::javaparser::ast::comments::comments_collection::CommentsCollection) -> crate::com::github::javaparser::parse_result::ParseResult {
		let mut self_ = ParseResult {
			result: null,
			problems: null,
			comments_collection: null,
			source_path: null,
		};

		self_.commentsCollection = comments_collection;
		self_.result = result;
		self_.problems = problems;
		self_
	}

	/// @return if parsing was successful, meaning no errors of any kind were encountered.
	pub fn is_successful(&self) -> bool {
		return self.problems.isEmpty() && self.result != null;
	}

	/// Calls the consumer with the result if parsing was succesful.
	pub fn if_successful(&self, consumer: &java::util::function::Consumer) {
		if self.is_successful() {
			consumer.accept(self.result);
		}
	}

	/// Associates a source path with this parse result. Returns {@code this} for chaining.
	/// <p>
	/// Notes:
	/// - Intended for use by infrastructure (e.g., {@code SourceRoot}) to publish the originating file path.
	/// - Should be called immediately after parsing and not modified afterwards to avoid surprises in concurrent contexts.
	/// - The provided path is expected to be absolute.
	pub fn set_source_path(&mut self, source_path: &java::nio::file::Path) -> crate::com::github::javaparser::parse_result::ParseResult {
		self.sourcePath = source_path;
		return self;
	}

	/// @return the list of encountered parsing problems. Empty when no problems were encountered.
	pub fn get_problems(&self) -> java::util::List {
		return self.problems;
	}

	/// @return the {@code i}'th encountered parsing problem. May throw <code>IndexOutOfBoundsException</code>.
	pub fn get_problem(&self, i: i32) -> crate::com::github::javaparser::problem::Problem {
		return self.get_problems().get(i);
	}

	/// @return the complete collection of comments encountered while parsing.
	pub fn get_comments_collection(&self) -> java::util::Optional {
		return Optional::ofNullable(self.comments_collection);
	}

	/// @return the AST of the parsed source code, or empty if parsing failed completely.
	pub fn get_result(&self) -> java::util::Optional {
		return Optional::ofNullable(self.result);
	}

	/// @return the absolute path to the source file this parse result originates from, or empty if no file parsing.
	pub fn get_source_path(&self) -> java::util::Optional {
		return Optional::ofNullable(self.sourcePath);
	}

	pub fn to_string(&self) -> java::lang::String {
		if self.is_successful() {
			return "Parsing successful";
		}
		let message: StringBuilder = StringBuilder::new("Parsing failed");
		if self.source_path != null {
			message.append(" for ").append(self.source_path);
		}
		message.append(":").append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
		for problem in self.problems {
			message.append(&problem.to_string()).append(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
		}
		return message.toString();
	}
}