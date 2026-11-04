package java2rust;

import com.github.javaparser.JavaParser;
import com.github.javaparser.ParseResult;
import com.github.javaparser.Problem;
import com.github.javaparser.StaticJavaParser;
import com.github.javaparser.ast.CompilationUnit;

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
		java.getResult().ifPresent((CompilationUnit unit) -> unit.setData(RustData.UNIT_PATH, path));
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
		java.getResult().get().accept(new DeclVisitor(transpiler, pkg, src), null);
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
