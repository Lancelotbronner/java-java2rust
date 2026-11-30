package java2rust;

import com.github.javaparser.JavaParser;
import com.github.javaparser.ParseResult;
import com.github.javaparser.Problem;
import com.github.javaparser.StaticJavaParser;
import com.github.javaparser.ast.CompilationUnit;
import com.github.javaparser.ast.Node;
import com.github.javaparser.resolution.SymbolResolver;
import org.jspecify.annotations.Nullable;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.StringJoiner;

public final class RustUnit {
	public final RustJar jar;
	public final Path path;
	public final RustPackage pkg;
	public final ParseResult<CompilationUnit> java;
	/// The unit's original source text, when parsed from a string
	/// (file units read it back from `path` in preanalyze).
	public @Nullable String source;

	public RustUnit(RustJar jar, RustPackage pkg, Path path) throws IOException {
		JavaParser parser = new JavaParser(StaticJavaParser.getParserConfiguration());
		this(jar, path, pkg, parser.parse(path));
	}

	public RustUnit(RustJar jar, Path path, RustPackage pkg, ParseResult<CompilationUnit> java) {
		this.jar = jar;
		this.path = path;
		this.pkg = pkg;
		this.java = java;
		// The parsed unit carries its file, so a diagnostic about any node in it
		// can name the source the node was printed from.
		java.getResult().ifPresent((CompilationUnit unit) -> {
			unit.setData(RustData.UNIT_PATH, path);
			// The configured symbol solver goes into the CompilationUnit only for a *successful*
			// parse (javaparser's own post-processor runs {@code result.ifSuccessful}), so one validator
			// complaint strips resolution from the whole file — even for a record with a non-static field,
			// which javac 25 rejects too ("field declaration must be static") — and the first
			// {@link Node.resolve} of any type in it (TranspilerTypeSolver.reload) then aborts the run
			// with "Symbol resolution not configured". Re-attach it and keep the AST: a partly valid
			// file still transpiles and its problems print as "// FIXME:" from {@link toString}.
			if (!java.isSuccessful())
				StaticJavaParser.getParserConfiguration()
					.getSymbolResolver()
					.ifPresent((SymbolResolver solver) -> unit.setData(
						Node.SYMBOL_RESOLVER_KEY,
						solver));
		});
		// A parse problem is a fact about the source: without a report the invalid construct
		// disappears and the rest of the file transpiles from a partial AST as if nothing happened.
		// {@link toString} puts it in the printed program, which only the single-snippet harness
		// renders, so it also goes to {@link Diagnostics} (file + javaparser's position).
		for (Problem problem : java.getProblems())
			jar.diagnostics.error("%s: parse problem: %s".formatted(
				path,
				problem.getVerboseMessage()));
	}

	public void preanalyze(JavaTranspiler transpiler) {
		if (java.getResult().isEmpty())
			return;
		String src = source;
		if (src == null) {
			try {
				src = Files.readString(path);
			} catch (IOException e) {
				src = "";
			}
		}
		java.getResult().get().accept(new JavaPreanalyzer(transpiler, pkg, src), null);
	}

	public boolean isSuccessful() {
		return java.isSuccessful();
	}

	public boolean hasProblems() {
		return !java.isSuccessful();
	}

	@Override
	public String toString() {
		StringJoiner problems = new StringJoiner("\n");
		for (Problem problem : java.getProblems())
			problems.add("// FIXME: %s".formatted(problem.getVerboseMessage()));
		String problemsString = problems.toString();

		StringBuilder sb = new StringBuilder(pkg.toString());
		if (!sb.isEmpty() && !problemsString.isEmpty())
			sb.append("\n\n");
		sb.append(problemsString);

		return sb.toString();
	}
}
