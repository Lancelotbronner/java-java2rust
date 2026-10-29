package java2rust;

import com.github.javaparser.ast.expr.MethodCallExpr;
import com.github.javaparser.resolution.declarations.ResolvedMethodDeclaration;

import java.util.HashSet;
import java.util.Objects;
import java.util.Set;

public class RustCalls {
	public final Set<FunctionInfo> callers = new HashSet<>();
	public final Set<FunctionInfo> callees = new HashSet<>();
	private final Set<ResolvedMethodDeclaration> unresolvedCalls = new HashSet<>();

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

	public void addCallee(MethodCallExpr expr) {
		//TODO: propagate mut self from method call to scope (target)
		unresolvedCalls.add(expr.resolve());
	}
}
