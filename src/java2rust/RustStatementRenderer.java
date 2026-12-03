package java2rust;

import com.github.javaparser.ast.stmt.Statement;
import org.jspecify.annotations.Nullable;

/// Statement rendering entry point sharing the visitor's output and analysis context.
final class RustStatementRenderer {
	private final JavaTranspiler transpiler;

	RustStatementRenderer(JavaTranspiler transpiler) {
		this.transpiler = transpiler;
	}

	String render(Statement statement, @Nullable FunctionInfo method) {
		RustVisitor visitor = new RustVisitor(transpiler);
		visitor.method = method;
		if (method != null)
			visitor.item = method.item();
		statement.accept(visitor, null);
		return visitor.toString();
	}
}
