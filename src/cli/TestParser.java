package cli;

import com.github.javaparser.JavaParser;
import com.github.javaparser.ParseResult;
import com.github.javaparser.ParserConfiguration;
import com.github.javaparser.Problem;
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
/// For every assertConversion(...) call in each test method, records the Java and Rust snippets.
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

		for (TypeDeclaration<?> type : cu.getTypes()) {
			if (!(type instanceof ClassOrInterfaceDeclaration cl))
				continue;
			for (MethodDeclaration method : cl.getMethods()) {
				int k = 0;
				var vars = new HashMap<String, String>();
				String name = method.getNameAsString();

				for (VariableDeclarator v : method.findAll(VariableDeclarator.class))
					if (v.getInitializer().isPresent())
						if (v.getInitializer().get() instanceof TextBlockLiteralExpr t)
							vars.put(v.getNameAsString(), t.getValue() + "\n");
						else if (v.getInitializer().get() instanceof StringLiteralExpr s)
							vars.put(v.getNameAsString(), s.getValue() + "\n");
				for (MethodCallExpr call : method.findAll(MethodCallExpr.class)) {
					if (!"assertConversion".equals(call.getNameAsString()))
						continue;
					List<Expression> callArgs = call.getArguments();
					if (callArgs.size() != 2) {
						System.err.printf(
							"WARN %s.%s: expected 2 args but got %d",
							suite,
							method.getNameAsString(),
							callArgs.size());
						continue;
					}
					String java = argText(callArgs.get(0), suite, name, k, "java", vars);
					String rust = argText(callArgs.get(1), suite, name, k, "rs", vars);
					if (java == null || rust == null)
						continue;
					Test test = new Test(suite, name, k, java, rust);
					tests.add(test);
					k++;
				}
			}
		}
	}

	private static String argText(
		Expression arg,
		String cls,
		String name,
		int k,
		String kind,
		Map<String, String> vars
	) {
		if (arg instanceof NameExpr n) {
			String v = vars.get(n.getNameAsString());
			if (v == null)
				System.err.printf(
					"WARN %s.%s #%d (%s): unresolved variable: %s%n",
					cls,
					name,
					k,
					kind,
					n.getNameAsString());
			return v;
		}
		if (arg instanceof TextBlockLiteralExpr t)
			return t.translateEscapes() + "\n";
		if (arg instanceof StringLiteralExpr s)
			return new TextBlockLiteralExpr(s.getValue()).translateEscapes() + "\n";
		System.err.printf(
			"WARN %s.%s #%d (%s): non-literal arg: %s%n",
			cls,
			name,
			k,
			kind,
			arg.getClass().getSimpleName());
		return null;
	}

	public record Test(String suite, String name, int ordinal, String java, String rust) {}
}
