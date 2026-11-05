package java2rust;

import com.github.javaparser.resolution.types.ResolvedType;
import org.jspecify.annotations.NonNull;
import org.jspecify.annotations.Nullable;

import java.util.LinkedHashSet;
import java.util.Set;

/// Rust info for one Java function declaration (method, constructor, or
/// initializer block). Stored on the declaration node itself (see
/// {@link RustData}) so every renderer shares a single analyzed instance.
public abstract class FunctionInfo {
	public final @Nullable RustItem item;
	/// The qualified signature (or the declaring type's FQN for initializers).
	public final String id;
	public final String name;
	public final RustVisibility visibility;
	public final RustTyParams typarams = new RustTyParams();
	public final RustParams params;
	public final Set<ResolvedType> thrown = new LinkedHashSet<>();
	public final RustCalls calls = new RustCalls();
	/// The rendered return type ("" for void), set during `analyze`.
	public String returnType;
	/// The rendered body, set during `analyze`.
	public String body;

	protected FunctionInfo(
		@Nullable RustItem item,
		String id,
		String name,
		RustVisibility visibility,
		RustParams params
	) {
		this.item = item;
		this.id = id;
		this.name = name;
		this.visibility = visibility;
		this.params = params;
	}

	public final void analyze(JavaTranspiler transpiler) {
		prepare(transpiler);
		calls.analyze(transpiler);
		// Assign all thrown errors
		for (FunctionInfo callee : calls.callees)
			thrown.addAll(callee.thrown());
		thrown(transpiler);
		render(transpiler);
	}

	/// Whether this member is static, which decides how an unqualified call inside
	/// it finds its receiver (a static member through its declaring type, an instance one
	/// through `self`). Constructors are never static; methods and initializer blocks ask
	/// their declaration.
	boolean isStatic() {
		return false;
	}

	/// Analyzes the type and value parameters (no-op when absent).
	protected void prepare(JavaTranspiler transpiler) {}

	/// Adds the exceptions declared on the declaration.
	protected void thrown(JavaTranspiler transpiler) {}

	/// Renders the body and return type.
	protected void render(JavaTranspiler transpiler) {}

	public @Nullable RustItem item() {
		return item;
	}

	public @NonNull RustParams params() {
		return params;
	}

	public RustCalls calls() {
		return calls;
	}

	public Set<ResolvedType> thrown() {
		return thrown;
	}
}
