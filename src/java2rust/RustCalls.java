package java2rust;

import com.github.javaparser.ast.expr.MethodCallExpr;
import com.github.javaparser.resolution.declarations.ResolvedMethodDeclaration;

import java.util.LinkedHashSet;
import java.util.Objects;
import java.util.Set;

public class RustCalls {
	public final Set<FunctionInfo> callers = new LinkedHashSet<>();
	public final Set<FunctionInfo> callees = new LinkedHashSet<>();
	private final Set<ResolvedMethodDeclaration> unresolvedCalls = new LinkedHashSet<>();
	/// The calls made on this instance: an implied or explicit `this` receiver, or a
	/// field owned by the enclosing class. A `&mut self` callee reached through one
	/// forces `&mut self` on the caller — see {@link JavaTranspiler.propagateSelfMut}.
	public final Set<ResolvedMethodDeclaration> selfCalls = new LinkedHashSet<>();

	public void analyze(JavaTranspiler transpiler) {
		callees.clear();
		unresolvedCalls
			.stream()
			.map(transpiler.registry::method)
			.filter(Objects::nonNull)
			.forEach(callees::add);
		unresolvedCalls.clear();
		callees.forEach(this::addCaller);
	}

	public void addCaller(FunctionInfo caller) {
		callers.add(caller);
	}

	/// {@code onSelf}: whether the call's receiver is the enclosing instance.
		public void addCallee(MethodCallExpr expr, boolean onSelf) {
		final ResolvedMethodDeclaration resolved = expr.resolve();
		unresolvedCalls.add(resolved);
		// A static member is called on the type, not the instance — even where the call is
		// written without a scope ({@link DeclVisitor.onSelf} reads that as `this`) — so it
		// can never be what forces `&mut self` on the caller.
		if (onSelf && !resolved.isStatic())
			selfCalls.add(resolved);
	}
}
