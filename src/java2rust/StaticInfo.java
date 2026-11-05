package java2rust;

import com.github.javaparser.ast.body.FieldDeclaration;
import com.github.javaparser.ast.body.VariableDeclarator;
import com.github.javaparser.ast.expr.BinaryExpr;
import com.github.javaparser.ast.expr.CastExpr;
import com.github.javaparser.ast.expr.Expression;
import com.github.javaparser.ast.expr.FieldAccessExpr;
import com.github.javaparser.ast.expr.LiteralExpr;
import com.github.javaparser.ast.expr.NameExpr;
import com.github.javaparser.ast.expr.UnaryExpr;
import com.github.javaparser.resolution.declarations.ResolvedFieldDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedValueDeclaration;
import org.jspecify.annotations.NonNull;
import org.jspecify.annotations.Nullable;

/// A static field, stored on its {@link VariableDeclarator} node.
public class StaticInfo {
	public final RustVisibility visibility;
	/// The Rust name of this static field.
	public final String name;
	public final String id;
	/// The Java static field declarator this static is stored on.
	public final VariableDeclarator java;
	public final ResolvedFieldDeclaration resolved;
	/// Whether the Java field is declared `final`.
	public final boolean javaFinal;
	public String rustType;
	public String rustInitializer;
	/// D-CONST: whether this static is promoted to a Rust `const`; see
	/// {@link promotable}. Only `const` may be declared inside an `impl` block,
	/// a `static` is a module-level global.
	public boolean isConst;
	private @Nullable Boolean promoted;

	StaticInfo(FieldDeclaration field, VariableDeclarator declarator) {
		this.visibility = RustVisibility.pub(field.isPublic());
		name = declarator.getNameAsString();
		javaFinal = field.isFinal();
		//TODO: Pass other modifiers from FieldDeclaration
		java = declarator;
		resolved = declarator.resolve().asField();
		rustType = declarator.getTypeAsString();
		id = resolved.declaringType().getId() + "." + declarator.getNameAsString();
	}

	public void analyze(JavaTranspiler transpiler) {
		this.rustType = describeType(transpiler);
		if (java.getInitializer().isPresent())
			// An array static is declared `&[T]`, so its initializer prints as a reference
			// (cf. RustVisitor's `sliceSite`).
			this.rustInitializer =
				transpiler.describe(java.getInitializer().get(), rustType.startsWith("&["));
		this.isConst = promotable(transpiler);
	}

	/// The static's type in Rust. javaparser converts a field type's arguments recursively
	/// and throws when one of them is unknown, so the solver's answer is taken inside a
	/// catch: the run keeps going, the crate is still generated, and the field falls back
	/// to the type as printed from the AST.
	private String describeType(JavaTranspiler transpiler) {
		try {
			return transpiler.typeMapper.describe(resolved.getType());
		} catch (Throwable e) {
			transpiler.diagnostics.error(
				"Cannot resolve the declared type of this static field: %s".formatted(Diagnostics.reason(e)), java);
			return transpiler.typeMapper.describe(java.getType());
		}
	}

	/// D-CONST: whether this static may be promoted to a Rust `const`: Java declared it
	/// `final` and its initializer is a compile-time constant. The answer is cached; while
	/// it is being computed this static counts as not constant, which breaks cycles between
	/// initializers that refer to each other.
	boolean promotable(JavaTranspiler transpiler) {
		if (promoted != null)
			return promoted;
		promoted = Boolean.FALSE;
		final @Nullable Expression initializer = java.getInitializer().orElse(null);
		promoted = javaFinal && initializer != null && constant(initializer, transpiler);
		return promoted;
	}

	/// D-CONST: whether an expression is a compile-time constant: literals combined by
	/// operators and casts, plus references to another constant static — own code through
	/// the {@link NameRegistry}, the JDK through D-JDK (the assumed `java` crate holds a
	/// primitive static as a const, e.g. `Integer.MAX_VALUE`).
	private static boolean constant(@NonNull Expression expr, JavaTranspiler transpiler) {
		if (expr instanceof LiteralExpr)
			return true;
		if (expr instanceof BinaryExpr b)
			return constant(b.getLeft(), transpiler) && constant(b.getRight(), transpiler);
		// ++/-- are side effects, so they cannot take part in a constant.
		if (expr instanceof UnaryExpr u)
			return (u.getOperator() == UnaryExpr.Operator.PLUS
				|| u.getOperator() == UnaryExpr.Operator.MINUS
				|| u.getOperator() == UnaryExpr.Operator.LOGICAL_COMPLEMENT
				|| u.getOperator() == UnaryExpr.Operator.BITWISE_COMPLEMENT)
				&& constant(u.getExpression(), transpiler);
		if (expr instanceof CastExpr c)
			return constant(c.getExpression(), transpiler);
		final @Nullable ResolvedFieldDeclaration field = fieldDeclaration(expr);
		if (field == null)
			return false;
		final String declaring = field.declaringType().getId();
		if (transpiler.typeMapper.isJdk(declaring))
			return field.getType().isPrimitive();
		final @Nullable RustItem item = transpiler.registry.item(declaring);
		if (item == null)
			return false;
		for (StaticInfo other : item.statics)
			if (other.name.equals(field.getName()))
				return other.promotable(transpiler);
		return false;
	}

	/// The field a {@link NameExpr} or {@link FieldAccessExpr} resolves to, null for anything
	/// else (a local, an enum constant, an unsolved name).
	private static @Nullable ResolvedFieldDeclaration fieldDeclaration(@NonNull Expression expr) {
		try {
			@Nullable ResolvedValueDeclaration value = null;
			if (expr instanceof FieldAccessExpr f)
				value = f.resolve();
			else if (expr instanceof NameExpr n)
				value = n.resolve();
			if (value == null || !value.isField())
				return null;
			return value.asField();
		} catch (Throwable t) {
			return null;
		}
	}

	@Override
	public String toString() {
		StringBuilder sb = new StringBuilder();
		sb.append(visibility);
		sb.append(isConst ? "const " : "static ");
		sb.append(name);
		sb.append(": ");
		sb.append(rustType);
		if (rustInitializer != null) {
			sb.append(" = ");
			sb.append(rustInitializer);
		}
		sb.append(";");
		return sb.toString();
	}
}
