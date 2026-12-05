package java2rust;

import com.github.javaparser.ast.body.ClassOrInterfaceDeclaration;
import com.github.javaparser.ast.body.ConstructorDeclaration;
import com.github.javaparser.ast.body.RecordDeclaration;
import com.github.javaparser.ast.stmt.BlockStmt;
import com.github.javaparser.ast.stmt.ExplicitConstructorInvocationStmt;
import com.github.javaparser.ast.stmt.Statement;
import com.github.javaparser.ast.type.ReferenceType;
import com.github.javaparser.resolution.declarations.ResolvedConstructorDeclaration;
import com.github.javaparser.resolution.types.ResolvedType;
import org.jspecify.annotations.Nullable;

import java.util.stream.Collectors;

/// Info for a `ConstructorDeclaration`, stored on the node (see {@link RustData}).
public class ConstructorInfo extends FunctionInfo {
	/// The instance a constructor body builds, named `self_`. Rust has no `self` before
	/// the value exists - `let mut self = …` is not even a binding (`error: `mut` must be
	/// followed by a named binding`) - so a body that uses the instance creates a local from
	/// a struct literal and mutates that. {@link RustVisitor} prints this name wherever a
	/// member body would print `self`; when the body does not use it, the literal is yielded
	/// directly instead.
	public static final String RECEIVER = "self_";
	public final ConstructorDeclaration java;
	public final ResolvedConstructorDeclaration resolved;
	/// The `super(…)`/`this(…)` call {@link render} folded into the struct literal instead
	/// of printing it as a body statement; {@link RustVisitor} recognizes it here so the
	/// composed {@link BaseFieldInfo} half is built exactly once.
	@Nullable ExplicitConstructorInvocationStmt consumed;

	public ConstructorInfo(
		RustItem item,
		ConstructorDeclaration java,
		ResolvedConstructorDeclaration resolved
	) {
		super(
			item,
			(resolved == null ? java.resolve() : resolved).getQualifiedSignature(),
			"new",
			RustVisibility.pub(java.isPublic()),
			new RustParams(null, java.getParameters()));
		this.java = java;
		this.resolved = resolved == null ? java.resolve() : resolved;
	}

	@Override
	public String toString() {
		return visibility + "fn " + name + typarams + params + returnType + body;
	}

	@Override
	protected void prepare(JavaTranspiler transpiler) {
		typarams.analyze(resolved, transpiler, item == null ? null : item.module);
		params.analyze(transpiler);
	}

	@Override
	protected void thrown(JavaTranspiler transpiler) {
		for (ReferenceType ty : java.getThrownExceptions())
			thrown.add(ty.resolve());
	}

	@Override
	protected void render(JavaTranspiler transpiler) {
		String successType = transpiler.typeMapper.describe(
			resolved.declaringType(),
			item == null ? null : item.module);
		returnType = " -> %s ".formatted(successType);
		// The literal comes first: describing the delegation call it may fold in needs this
		// constructor as the visitor's member, which is how {@link consumed} gets recorded
		// before the body prints.
		final String binding = modeled() ? this.binding(transpiler) : null;
		body = transpiler.describe(java.getBody(), this);
		if (binding != null)
			body = assemble(body, binding);
		if (!thrown.isEmpty()) {
			String errorType = thrown.stream()
				.map(ResolvedType::describe)
				.sorted()
				.collect(Collectors.joining(" | "));
			returnType = " /* thrown(%s) */%s".formatted(errorType, returnType);
		}
	}

	/// Whether this constructor builds a struct the model renders field by field: a class
	/// or a record (its components are the fields). An interface prints no constructor; an
	/// anonymous class ({@link RustItem.anon}) and an enum keep the body as it prints - the
	/// anon struct has no analyzed fields and {@link RustRender.renderEnum} does not print
	/// an enum's constructors at all.
	private boolean modeled() {
		if (item == null || item.anon != null)
			return false;
		if (item.java instanceof RecordDeclaration)
			return true;
		return item.java instanceof ClassOrInterfaceDeclaration d && !d.isInterface();
	}

	/// The value bound to {@link RECEIVER}: the sibling constructor a `this(…)` call
	/// delegates to, or this item's struct literal - one entry per field from
	/// {@link FieldInfo.defaultValue}, with the {@link BaseFieldInfo} entry taken from a
	/// `super(…)` call instead of the implicit no-argument one Java supplies.
	private String binding(JavaTranspiler transpiler) {
		final ExplicitConstructorInvocationStmt inv = delegated();
		if (inv == null)
			return literal(transpiler, null);
		// Described while {@link consumed} is still unset, so {@link RustVisitor} prints it
		// as the plain `<class>::new(<args>)` call every other construction is.
		final String printed = transpiler.describe(inv, this).trim();
		final String call = printed.endsWith(";") ? printed.substring(
			0,
			printed.length() - 1) : printed;
		if (!(call.contains("::new") && (inv.isThis() || composesBase())))
			// Nothing to fold in: `outer.super(…)` printed a comment, a `super(…)` of a class
			// with no composed half builds no field - the statement stays in the body.
			return literal(transpiler, null);
		consumed = inv;
		if (inv.isThis())
			// The sibling constructor already filled in every field, this half included.
			return call;
		return literal(transpiler, call);
	}

	/// The body with the value spliced in. A body that refers to {@link RECEIVER} binds it
	/// before its statements and yields it at the end; otherwise the value itself is the
	/// body's final expression, after any statements that do not use the instance.
	private String assemble(final String block, final String binding) {
		final int open = block.indexOf("{");
		final int close = block.lastIndexOf("}");
		if (open < 0 || close <= open)
			// No block to splice into: an unhandled construct printed in place of the body.
			return block;
		// The statements keep their own indentation; only the whitespace the block left
		// before its `}` goes, so the yielded value lands on the line after the last statement.
		final String inner = block.substring(open + 1, close).replaceAll("[ \\t\\r\\n]+$", "");
		if (!inner.contains(RECEIVER)) {
			final String body = inner.isEmpty() || inner.startsWith("\n") || inner.startsWith("\r") ? inner : "\n" + inner;
			return block.substring(0, open + 1) + (body.isEmpty() ? "\n\t" : body + "\n\t") + binding + "\n}";
		}
		return block.substring(
			0,
			open + 1) + "\n\tlet mut " + RECEIVER + " = " + binding + ";" + (inner.isEmpty() ? "" : "\n" + inner) + "\n\t" + RECEIVER + "\n}";
	}

	/// The delegation call that starts this constructor's body, if any - Java allows only
	/// one of the two forms, and only as the first statement.
	private @Nullable ExplicitConstructorInvocationStmt delegated() {
		final BlockStmt block = java.getBody();
		if (block == null || block.getStatements().isEmpty())
			return null;
		final Statement first = block.getStatements().get(0);
		return first instanceof ExplicitConstructorInvocationStmt inv ? inv : null;
	}

	/// The struct literal of this item. Fields with Java initializers use the struct's field
	/// defaults; the remaining fields get Java's default value. `call` replaces the `base`
	/// entry with the superclass constructor Java would have called with these arguments.
	/// A unit struct (no fields) is its own value.
	private String literal(JavaTranspiler transpiler, final @Nullable String call) {
		if (item.fields.isEmpty())
			return item.name;
		final StringBuilder sb = new StringBuilder();
		sb.append(item.name).append(" {\n");
		final boolean hasDefaults = item.fields.stream().anyMatch(FieldInfo::hasDefault);
		for (FieldInfo field : item.fields) {
			if (field.hasDefault())
				continue;
			final String value = call != null && field instanceof BaseFieldInfo ? call : field.defaultValue(
				transpiler);
			sb.append("\t\t").append(field.name).append(": ").append(value).append(",\n");
		}
		if (hasDefaults)
			sb.append("\t\t..\n");
		sb.append("\t}");
		return sb.toString();
	}

	/// Whether this class composes its superclass at all - only then does a `super(…)`
	/// call have a field to land in.
	private boolean composesBase() {
		return item.fields.stream().anyMatch(field -> field instanceof BaseFieldInfo);
	}
}
