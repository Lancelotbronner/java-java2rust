package java2rust;

import com.github.javaparser.ast.body.MethodDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedMethodDeclaration;
import org.jspecify.annotations.NonNull;
import org.jspecify.annotations.Nullable;

import java.util.Collection;
import java.util.HashMap;
import java.util.Map;

/// Everything the transpiler knows across all crates: type id → Rust
/// name, type id → IR item, and qualified method signature →
/// {@link FunctionInfo} (so a single info is shared per Java method).
/// Unregistered ids print as {@code /* Java */}.
public final class NameRegistry {
	public final Diagnostics diagnostics;
	private final Map<String, String> names = new HashMap<>();
	private final Map<String, RustItem> items = new HashMap<>();
	private final Map<String, FunctionInfo> methods = new HashMap<>();

	public NameRegistry(Diagnostics diagnostics) {
		this.diagnostics = diagnostics;
	}

	public void register(RustItem item) {
		names.put(item.id(), item.path());
		items.put(item.id(), item);
	}

	/// The registered IR item for a resolved type id, if any.
	public @Nullable RustItem item(String id) {
		return items.get(id);
	}

	public void registerName(String id, String name) {
		names.put(id, name);
	}

	public String nameOf(String id) {
		return names.get(id);
	}

	public String nameOf(String id, String defaultValue) {
		String name = names.get(id);
		return name == null ? defaultValue : name;
	}

	public void register(FunctionInfo method) {
		methods.put(method.id, method);
	}

	public @Nullable FunctionInfo method(@NonNull String qualifiedSignature) {
		FunctionInfo m = methods.get(qualifiedSignature);
		if (m == null)
			diagnostics.error("Unknown method (not registered) '%s'".formatted(qualifiedSignature));
		return m;
	}

	public @Nullable FunctionInfo method(@NonNull ResolvedMethodDeclaration resolved) {
		return methods.get(resolved.getQualifiedSignature());
	}

	/// Every registered method info, for passes that walk the whole call graph
	/// (see {@link JavaTranspiler.propagateSelfMut}).
	@NonNull public Collection<FunctionInfo> allMethods() {
		return methods.values();
	}

	/// The info for a method declaration, created (and stored on the node)
	/// when the declaration was not visited by the preanalyze pass.
	public @NonNull FunctionInfo method(@NonNull MethodDeclaration decl) {
		MethodInfo method = RustData.method(decl);
		if (method == null) {
			method = new MethodInfo(null, decl, decl.resolve());
			decl.setData(RustData.METHOD, method);
			methods.put(method.id, method);
		}
		return method;
	}
}
