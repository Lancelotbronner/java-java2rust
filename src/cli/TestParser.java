package cli;

import com.github.javaparser.JavaParser;
import com.github.javaparser.ParseResult;
import com.github.javaparser.ParserConfiguration;
import com.github.javaparser.Problem;
import com.github.javaparser.Position;
import com.github.javaparser.Range;
import com.github.javaparser.ast.CompilationUnit;
import com.github.javaparser.ast.body.ClassOrInterfaceDeclaration;
import com.github.javaparser.ast.body.MethodDeclaration;
import com.github.javaparser.ast.body.TypeDeclaration;
import com.github.javaparser.ast.body.VariableDeclarator;
import com.github.javaparser.ast.expr.*;

import java.io.File;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.*;

/// Extracts (java, rust) pairs from java2rust JUnit test files.
/// For every assertConversion(...) call in each test method, records the Java and Rust snippets
/// together with the position of the literal each came from, so a tool can point at — and rewrite —
/// a snippet in its test file.
public class TestParser {
	public final JavaParser parser;
	public final List<Test> tests = new ArrayList<>();

	public TestParser(ParserConfiguration.LanguageLevel languageLevel) {
		var config = new ParserConfiguration().setLanguageLevel(languageLevel);
		parser = new JavaParser(config);
	}

	/// Parses a Java snippet, returning the result (including any problems).
	public ParseResult<CompilationUnit> parse(String java) {
		return parser.parse(java);
	}

	public void process(File file) {
		File[] items = file.listFiles();
		if (items != null) {
			for (File item : items)
				process(item);
			return;
		}
		if (!file.getName().endsWith(".java"))
			return;

		Path path = file.toPath();
		String suite = file.getName().replace(".java", "");
		String contents;
		try {
			contents = Files.readString(path);
		} catch (IOException e) {
			System.err.printf("PARSE %s: %s%n", suite, e);
			return;
		}

		ParseResult<CompilationUnit> result = parser.parse(contents);
		if (!result.isSuccessful() || result.getResult().isEmpty()) {
			for (Problem p : result.getProblems())
				System.err.printf("PARSE %s: %s%n", suite, p);
			return;
		}

		CompilationUnit cu = result.getResult().get();

		// Offsets where each line of the file begins, to turn a line:column into an offset in
		// `contents` — which is what makes a snippet rewritable in place.
		int[] lineStart = lineOffsets(contents);

		for (TypeDeclaration<?> type : cu.getTypes()) {
			if (!(type instanceof ClassOrInterfaceDeclaration cl))
				continue;
			for (MethodDeclaration method : cl.getMethods()) {
				int k = 0;
				var vars = new HashMap<String, Snippet>();
				String name = method.getNameAsString();

				for (VariableDeclarator v : method.findAll(VariableDeclarator.class))
					if (v.getInitializer().isPresent())
						if (v.getInitializer().get() instanceof TextBlockLiteralExpr t)
							vars.put(v.getNameAsString(), snippet(t.getValue() + "\n", t, contents, lineStart));
						else if (v.getInitializer().get() instanceof StringLiteralExpr s)
							vars.put(v.getNameAsString(), snippet(s.getValue() + "\n", s, contents, lineStart));
				for (MethodCallExpr call : method.findAll(MethodCallExpr.class)) {
					if (!"assertConversion".equals(call.getNameAsString()))
						continue;
					List<Expression> callArgs = call.getArguments();
					if (callArgs.size() != 2) {
						System.err.printf(
							"WARN %s:%d: expected 2 args but got %d",
							path,
							callLine(call),
							callArgs.size());
						continue;
					}
					Where where = new Where(path.toString(), callLine(call), suite, name, k);
					Snippet java = argSnippet(callArgs.get(0), where, "java", vars, contents, lineStart);
					Snippet rust = argSnippet(callArgs.get(1), where, "rust", vars, contents, lineStart);
					if (java == null || rust == null)
						continue;
					Test test = new Test(where, java, rust);
					tests.add(test);
					k++;
				}
			}
		}
	}

/// Resolves a call argument to the snippet it holds, following a local variable back to the
/// literal its value came from.
	private static Snippet argSnippet(
		Expression arg,
		Where where,
		String kind,
		Map<String, Snippet> vars,
		String contents,
		int[] lineStart
	) {
		if (arg instanceof NameExpr n) {
			Snippet v = vars.get(n.getNameAsString());
			if (v == null)
				System.err.printf("%s (%s): unresolved variable: %s%n", where.describe(), kind, n.getNameAsString());
			return v;
		}
		if (arg instanceof TextBlockLiteralExpr t)
			return snippet(t.translateEscapes() + "\n", t, contents, lineStart);
		if (arg instanceof StringLiteralExpr s)
			return snippet(new TextBlockLiteralExpr(s.getValue()).translateEscapes() + "\n", s, contents, lineStart);
		System.err.printf("%s (%s): non-literal arg: %s%n", where.describe(), kind, arg.getClass().getSimpleName());
		return null;
	}

/// Pairs a snippet with the range its literal occupies in the file: `start` is the offset of the
/// literal first character, `end` one past the last, so the raw literal with its delimiters is
/// `contents.substring(start, end)`.
	private static Snippet snippet(String text, Expression literal, String contents, int[] lineStart) {
		Optional<Range> range = literal.getRange();
		if (range.isEmpty())
			return new Snippet(canonical(text), 0, 0, -1, -1);
		Range at = range.get();
		return new Snippet(
			canonical(text),
			at.begin.line,
			at.begin.column,
			offset(lineStart, at.begin),
			offset(lineStart, at.end) + 1);
	}

/// A snippet as the tests compare it: trimmed, with exactly one trailing newline. A text block
/// may already end in a line terminator (or carry trailing indentation), hence the round trip.
	private static String canonical(String text) {
		return text.stripTrailing() + "\n";
	}

/// The offset in the file of a (1-based) line:column position.
	private static int offset(int[] lineStart, Position at) {
		return lineStart[at.line - 1] + at.column - 1;
	}

/// The line an assertConversion call sits on, for the warnings.
	private static int callLine(MethodCallExpr call) {
		return call.getRange().map(r -> r.begin.line).orElse(0);
	}

/// `lineStart[n - 1]` is the offset in the file where line `n` begins.
	private static int[] lineOffsets(String contents) {
		List<Integer> starts = new ArrayList<>(1);
		starts.add(0);
		for (int i = 0; i < contents.length(); i++)
			if (contents.charAt(i) == '\n')
				starts.add(i + 1);
		int[] offsets = new int[starts.size()];
		for (int i = 0; i < starts.size(); i++)
			offsets[i] = starts.get(i);
		return offsets;
	}

	public record Test(Where where, Snippet java, Snippet rust) {}

	public record Snippet(String text, int line, int column, int start, int end) {}

	public record Where(String file, int line, String suite, String name, int ordinal) {
		public String describe() {
			return "%s:%d %s.%s #%d".formatted(file, line, suite, name, ordinal);
		}
	}
}
