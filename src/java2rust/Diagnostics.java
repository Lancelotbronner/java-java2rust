package java2rust;

import com.github.javaparser.Range;
import com.github.javaparser.ast.Node;
import com.github.javaparser.ast.body.ConstructorDeclaration;
import com.github.javaparser.ast.body.InitializerDeclaration;
import com.github.javaparser.ast.body.MethodDeclaration;
import com.github.javaparser.ast.body.TypeDeclaration;
import com.github.javaparser.ast.expr.ObjectCreationExpr;
import com.github.javaparser.resolution.MethodAmbiguityException;
import com.github.javaparser.resolution.UnsolvedSymbolException;

import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Pattern;

import org.jspecify.annotations.Nullable;

import java.util.LinkedHashSet;
import java.util.Set;

/// Collects diagnostic messages during the pipeline and mirrors them to
/// stderr. Every message is recorded as a single line: javaparser's resolution
/// exceptions embed whole node dumps, which otherwise turn one diagnostic into
/// hundreds of lines. The collected lines are what {@link JavaTranspiler}
/// writes into {@link LOG_FILE} beside the generated sources.
public final class Diagnostics {
	/// Name of the file the collected diagnostics are written to.
	public static final String LOG_FILE = "stderr.log";

	/// Longest message kept verbatim; a longer one is cut here and marked with
	/// an ellipsis. The head of a diagnostic identifies the construct, the tail
	/// (usually a dumped node) does not.
	public static final int MESSAGE_LIMIT = 400;

	/// Every message produced by this run, deduplicated by its printed form,
	/// in first-seen order.
	private final Set<String> seen = new LinkedHashSet<>();

	/// Roots that printed source paths are made relative to, in registration order.
	/// A whole user path — `/Users/<name>/.m2/repository/info/picocli/picocli/4.7.7/…` —
	/// states nothing a reader can act on and pushes the message itself off the line.
	private final List<Path> roots = new ArrayList<>();

	/// Registers where a `--sources` entry or a sources jar was read from, so a
	/// diagnostic about a unit under it names that unit relative to the root:
	/// `src/java2rust/RustCalls.java` for a source directory, `picocli-4.7.7-sources.jar/picocli/CommandLine.java`
	/// for a jar entry — the jar's own file name is what identifies the dependency, the
	/// repository layout above it is not information.
	public void sourceRoot(final Path root) {
		roots.add(root);
	}

	/// `file` as a diagnostic prints it: the subpath under the longest registered root
	/// that contains it — prefixed with that root's own file name when the root is a jar
	/// entry, since the entry alone would not say which dependency it came from — or the
	/// path unchanged when no root matches (a unit parsed from a string, for one).
	public String display(final Path file) {
		String path = file.toString();
		String sub = null;
		String prefix = null;
		String jar = "";
		for (Path root : roots) {
			String rootPath = root.toString();
			if (!path.startsWith(rootPath + "/") || (prefix != null && rootPath.length() <= prefix.length()))
				continue;
			prefix = rootPath;
			sub = path.substring(rootPath.length() + 1);
			String name = root.getFileName().toString();
			jar = name.endsWith(".jar") ? name + "/" : "";
		}
		return sub == null ? path : jar + sub;
	}

	/// Prints the message to stderr the first time this message is seen; later
	/// duplicates are recorded but not printed.
	public void error(final String message) {
		String printed = oneLine(message);
		if (seen.add(printed))
			System.err.println(printed);
	}

	/// Prints the message to stderr on every call (no deduplication); the printed
	/// line is stored once.
	public void errorEveryTime(final String message) {
		seen.add(oneLine(message));
		System.err.println(oneLine(message));
	}

	/// Records a diagnostic about a Java node together with where that node sits:
	/// the unit's file, the node's line and column, and the declaration being printed.
	/// javaparser's resolution failures only name what stayed unknown, which is not
	/// enough to go back and read the source.
	public void error(final String message, final @Nullable Node at) {
		String where = locate(at);
		if (where.isEmpty())
			error(message);
		else
			error(where + message);
	}

	/// Why a resolution attempt failed, named by kind. javaparser's own text puts
	/// the decisive symbol at the end of the expression it failed in — where
	/// {@link MESSAGE_LIMIT} cuts it off — embeds whole node dumps nobody reads, and
	/// is empty for some failures, which used to print as "null".
	public static String reason(final Throwable e) {
		if (e instanceof StackOverflowError)
			return "the resolution recursed until the stack ran out: a type that ends up referring to itself";
		if (e instanceof MethodAmbiguityException)
			return "several overloads match these arguments and javaparser cannot pick the most applicable one: a null or numeric literal argument, or a type parameter that stayed unbound";
		if (e instanceof UnsolvedSymbolException unsolved)
			return explain(unsolved.getName());
		String message = e.getLocalizedMessage();
		if (message == null || message.isBlank())
			return "%s with no message".formatted(e.getClass().getSimpleName());
		// javaparser's context classes often throw with nothing but a type or declaration name in the
		// message slot — `ContextHelper:52` passes `typeDeclaration.toString()` (an identity dump),
		// `MethodCallExprContext:646` a `getClass().getCanonicalName()` — which states no failure at all
		// beyond the kind the solver could not use. Keep that kind, drop the per-object hash.
		if (SOLVER_NAME_DUMP.matcher(message).matches())
			return "the solver reached %s, which it cannot use here".formatted(kind(message));
		// Any other message: name the throwable. The exception class is what tells a reader the
		// solver refused a resolution step rather than failed to find a name.
		return "%s: %s".formatted(e.getClass().getSimpleName(), message);
	}
	
	/// A message that is nothing but a qualified java name, its identity hash optional: javaparser
	/// throws these from its context classes (`ResolvedLambdaConstraintType`,
	/// `…JavaParserAnnotationDeclaration@76ba9e72`).
	private static final Pattern SOLVER_NAME_DUMP =
		Pattern.compile("[a-z0-9$]+(\\.[a-zA-Z0-9$]+)+(\\@[0-9a-f]+)?");

	/// The name's own last segment: after the package dots, before an identity hash.
	private static String kind(final String dump) {
		int at = dump.lastIndexOf('@');
		int dot = dump.lastIndexOf('.', at);
		return dump.substring(dot + 1, at < 0 ? dump.length() : at);
	}

	/// An unsolved symbol is either a bare name the solver never heard of or a whole sentence
	/// the solver wrote for itself (javaparser's symbol solver puts those in the same slot); say
	/// which of the two it is, since the sentence already explains itself.
	private static String explain(final String name) {
		if (!name.contains(" "))
			return "'%s' is unknown to the symbol solver: nothing of that name is in scope here".formatted(name);
		return "the symbol solver gave up: " + name;
	}

	/// Where a node is, as `<file>:<line>:<col> in <Type>#<member>`; empty when
	/// neither the file nor the node's range is known, which leaves the message
	/// with its old, construct-only shape.
	private String locate(final @Nullable Node node) {
		if (node == null)
			return "";
		StringBuilder sb = new StringBuilder();
		Path file = RustData.unitPath(node);
		if (file != null)
			sb.append(display(file));
		Range range = node.getRange().orElse(null);
		if (range != null) {
			if (!sb.isEmpty())
				sb.append(':');
			sb.append(range.begin.line).append(':').append(range.begin.column);
		}
		String member = enclosingMember(node);
		if (!member.isEmpty()) {
			if (!sb.isEmpty())
				sb.append(' ');
			sb.append("in ").append(member);
		}
		if (sb.isEmpty())
			return "";
		sb.append(": ");
		return sb.toString();
	}

	/// The declaration a node sits in, as `Type` for a field or type body and
	/// `Type#method` for a method (`new` for a constructor, `init` for an
	/// initializer) — the function the printed output belongs to.
	private static String enclosingMember(final Node node) {
		String member = null;
		String type = null;
		for (Node p = node; p != null; p = p.getParentNode().orElse(null)) {
			if (p instanceof TypeDeclaration declared) {
				type = declared.getName().asString();
				if (member != null)
					break;
			} else if (p instanceof ObjectCreationExpr created) {
				type = created.getType().getName().asString();
				if (member != null)
					break;
			} else if (member == null) {
				if (p instanceof MethodDeclaration method)
					member = method.getName().asString();
				else if (p instanceof ConstructorDeclaration)
					member = "new";
				else if (p instanceof InitializerDeclaration)
					member = "init";
			}
		}
		if (type == null)
			return member == null ? "" : member;
		if (member == null)
			return type;
		return type + "#" + member;
	}

	/// The collected diagnostics, one message per line.
	public String log() {
		StringBuilder sb = new StringBuilder();
		for (String message : seen)
			sb.append(message).append('\n');
		return sb.toString();
	}

	/// The printed form of a message: whitespace runs — including a dumped node's
	/// newlines — collapse to single spaces, and anything past {@link MESSAGE_LIMIT}
	/// is replaced by an ellipsis.
	private static String oneLine(final String message) {
		String line = message.strip().replaceAll("\\s+", " ");
		if (line.length() <= MESSAGE_LIMIT)
			return line;
		return line.substring(0, MESSAGE_LIMIT) + "…";
	}
}
