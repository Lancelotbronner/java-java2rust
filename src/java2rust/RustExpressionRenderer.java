package java2rust;

import com.github.javaparser.ast.expr.Expression;

/// Expression rendering entry point. Statement and expression entry points share
/// the visitor's formatting and name-resolution rules, while keeping their callers explicit.
final class RustExpressionRenderer {
	private final JavaTranspiler transpiler;

	RustExpressionRenderer(JavaTranspiler transpiler) {
		this.transpiler = transpiler;
	}

	String render(Expression expression, boolean sliceSite) {
		RustVisitor visitor = new RustVisitor(transpiler);
		visitor.sliceSite = sliceSite;
		expression.accept(visitor, null);
		return visitor.toString();
	}
}
