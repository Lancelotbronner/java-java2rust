use javaparser_core::com::github::javaparser::range::Range;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration;
use javaparser_core::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration;
use javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
use javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration;
use javaparser_core::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr;
use javaparser_core::com::github::javaparser::resolution::method_ambiguity_exception::MethodAmbiguityException;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use java::nio::file::Path;
use java::util::ArrayList;
use java::util::List;
use java::util::regex::Pattern;
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::util::LinkedHashSet;
use java::util::Set;

/// /// Collects diagnostic messages during the pipeline and mirrors them to
/// /// stderr. Every message is recorded as a single line: javaparser's resolution
/// /// exceptions embed whole node dumps, which otherwise turn one diagnostic into
/// /// hundreds of lines. The collected lines are what {@link JavaTranspiler}
/// /// writes into {@link LOG_FILE} beside the generated sources.
pub struct Diagnostics {
	seen: java::util::Set,
	roots: java::util::List,
}

impl Diagnostics {
	pub const LOG_FILE: java::lang::String = "stderr.log";

	pub const MESSAGE_LIMIT: i32 = 400;

	/// /// Registers where a `--sources` entry or a sources jar was read from, so a
	/// /// diagnostic about a unit under it names that unit relative to the root:
	/// /// `src/java2rust/RustCalls.java` for a source directory, `picocli-4.7.7-sources.jar/picocli/CommandLine.java`
	/// /// for a jar entry — the jar's own file name is what identifies the dependency, the
	/// /// repository layout above it is not information.
	pub fn source_root(&self, root: &java::nio::file::Path) {
		self.roots.add(root);
	}

	/// /// `file` as a diagnostic prints it: the subpath under the longest registered root
	/// /// that contains it — prefixed with that root's own file name when the root is a jar
	/// /// entry, since the entry alone would not say which dependency it came from — or the
	/// /// path unchanged when no root matches (a unit parsed from a string, for one).
	pub fn display(&self, file: &java::nio::file::Path) -> java::lang::String {
		let path: String = file.toString();
		let mut sub: String = null;
		let mut prefix: String = null;
		let mut jar: String = "";
		for root in self.roots {
			let root_path: String = root.toString();
			if !path.startsWith(root_path + "/") || (prefix != null && root_path.length() <= prefix.length()) {
				continue;
			}
			prefix = root_path;
			sub = path.substring(root_path.length() + 1);
			let name: String = root.getFileName().toString();
			jar = if name.endsWith(".jar") { name + "/" } else { "" };
		}
		return if sub == null { path } else { jar + sub };
	}

	/// /// Prints the message to stderr the first time this message is seen; later
	/// /// duplicates are recorded but not printed.
	pub fn error(&self, message: &java::lang::String) {
		let printed: String = crate::java2rust::diagnostics::Diagnostics::one_line(message);
		if self.seen.add(printed) {
			System::err.println(printed);
		}
	}

	/// /// Prints the message to stderr on every call (no deduplication); the printed
	/// /// line is stored once.
	pub fn error_every_time(&self, message: &java::lang::String) {
		self.seen.add(&crate::java2rust::diagnostics::Diagnostics::one_line(message));
		System::err.println(&crate::java2rust::diagnostics::Diagnostics::one_line(message));
	}

	/// /// Records a diagnostic about a Java node together with where that node sits:
	/// /// the unit's file, the node's line and column, and the declaration being printed.
	/// /// javaparser's resolution failures only name what stayed unknown, which is not
	/// /// enough to go back and read the source.
	pub fn error(&self, message: &java::lang::String, at: &javaparser_core::com::github::javaparser::ast::node::Node) {
		let r#where: String = self.locate(at);
		if r#where.isEmpty() {
			self.error(message);
		}else {self.error(r#where + message);
		}
	}

	/// /// Why a resolution attempt failed, named by kind. javaparser's own text puts
	/// /// the decisive symbol at the end of the expression it failed in — where
	/// /// {@link MESSAGE_LIMIT} cuts it off — embeds whole node dumps nobody reads, and
	/// /// is empty for some failures, which used to print as "null".
	pub fn reason(e: &java::lang::Throwable) -> java::lang::String {
		if java::lang::instance_of::<StackOverflowError>(e) {
			return "the resolution recursed until the stack ran out: a type that ends up referring to itself";
		}
		if java::lang::instance_of::<MethodAmbiguityException>(e) {
			return "several overloads match these arguments and javaparser cannot pick the most applicable one: a null or numeric literal argument, or a type parameter that stayed unbound";
		}
		if java::lang::instance_of::<UnsolvedSymbolException>(e) {
			return crate::java2rust::diagnostics::Diagnostics::explain(&unsolved.get_name());
		}
		let message: String = e.getLocalizedMessage();
		if message == null || message.isBlank() {
			return "%s with no message".formatted(&e.getClass().getSimpleName());
		}
		// beyond the kind the solver could not use. Keep that kind, drop the per-object hash.
		if crate::java2rust::diagnostics::SOLVER_NAME_DUMP.matcher(message).matches() {
			return "the solver reached %s, which it cannot use here".formatted(&crate::java2rust::diagnostics::Diagnostics::kind(message));
		}
		// solver refused a resolution step rather than failed to find a name.
		return "%s: %s".formatted(&e.getClass().getSimpleName(), message);
	}

	/// /// The name's own last segment: after the package dots, before an identity hash.
	fn kind(dump: &java::lang::String) -> java::lang::String {
		let at: i32 = dump.lastIndexOf('@');
		let dot: i32 = dump.lastIndexOf('.', at);
		return dump.substring(dot + 1, if at < 0 { dump.length() } else { at });
	}

	/// /// An unsolved symbol is either a bare name the solver never heard of or a whole sentence
	/// /// the solver wrote for itself (javaparser's symbol solver puts those in the same slot); say
	/// /// which of the two it is, since the sentence already explains itself.
	fn explain(name: &java::lang::String) -> java::lang::String {
		if !name.contains(" ") {
			return "'%s' is unknown to the symbol solver: nothing of that name is in scope here".formatted(name);
		}
		return "the symbol solver gave up: " + name;
	}

	/// /// Where a node is, as `<file>:<line>:<col> in <Type>#<member>`; empty when
	/// /// neither the file nor the node's range is known, which leaves the message
	/// /// with its old, construct-only shape.
	fn locate(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> java::lang::String {
		if node == null {
			return "";
		}
		let sb: StringBuilder = StringBuilder::new();
		let file: Path = RustData::unit_path(node)?;
		if file != null {
			sb.append(&self.display(file));
		}
		let range: Range = node.get_range().orElse(null);
		if range != null {
			if !sb.isEmpty() {
				sb.append(':');
			}
			sb.append(range.begin.line).append(':').append(range.begin.column);
		}
		let member: String = crate::java2rust::diagnostics::Diagnostics::enclosing_member(node);
		if !member.isEmpty() {
			if !sb.isEmpty() {
				sb.append(' ');
			}
			sb.append("in ").append(member);
		}
		if sb.isEmpty() {
			return "";
		}
		sb.append(": ");
		return sb.toString();
	}

	/// /// The declaration a node sits in, as `Type` for a field or type body and
	/// /// `Type#method` for a method (`new` for a constructor, `init` for an
	/// /// initializer) — the function the printed output belongs to.
	fn enclosing_member(node: &javaparser_core::com::github::javaparser::ast::node::Node) -> java::lang::String {
		let mut member: String = null;
		let mut r#type: String = null;
		{
			let mut p: Node = node;
			while p != null {
				if java::lang::instance_of::<TypeDeclaration>(p) {
					r#type = declared.get_name().as_string();
					if member != null {
						break;
					}
				} else if java::lang::instance_of::<ObjectCreationExpr>(p) {
					r#type = created.get_type().get_name().as_string();
					if member != null {
						break;
					}
				} else if member == null {
					if java::lang::instance_of::<MethodDeclaration>(p) {
						member = method.get_name().as_string();
					}else if java::lang::instance_of::<ConstructorDeclaration>(p) {
						member = "new";
					}else if java::lang::instance_of::<InitializerDeclaration>(p) {
						member = "init";
					}
				}
				p = p.get_parent_node().orElse(null);
			}
		}
		if r#type == null {
			return if member == null { "" } else { member };
		}
		if member == null {
			return r#type;
		}
		return r#type + "#" + member;
	}

	/// /// The collected diagnostics, one message per line.
	pub fn log(&self) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		for message in self.seen {
			sb.append(message).append('\n');
		}
		return sb.toString();
	}

	/// /// The printed form of a message: whitespace runs — including a dumped node's
	/// /// newlines — collapse to single spaces, and anything past {@link MESSAGE_LIMIT}
	/// /// is replaced by an ellipsis.
	fn one_line(message: &java::lang::String) -> java::lang::String {
		let line: String = message.strip().replaceAll("\\s+", " ");
		if line.length() <= crate::java2rust::diagnostics::Diagnostics::MESSAGE_LIMIT {
			return line;
		}
		return line.substring(0, crate::java2rust::diagnostics::Diagnostics::MESSAGE_LIMIT) + "…";
	}
}

static SOLVER_NAME_DUMP: java::util::regex::Pattern = Pattern::compile("[a-z0-9$]+(\\.[a-zA-Z0-9$]+)+(\\@[0-9a-f]+)?");