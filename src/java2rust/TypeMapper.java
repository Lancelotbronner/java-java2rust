package java2rust;

import com.github.javaparser.ast.type.Type;
import com.github.javaparser.resolution.declarations.ResolvedInterfaceDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedReferenceTypeDeclaration;
import com.github.javaparser.resolution.types.ResolvedReferenceType;
import com.github.javaparser.resolution.types.ResolvedType;
import org.jspecify.annotations.NonNull;
import org.jspecify.annotations.Nullable;

import java.util.function.Supplier;

/// Maps Java types to their printed Rust names: the primitive table, lookup through the
/// {@link NameRegistry}, and — per D-JDK — paths into the assumed `java` crate for JDK
/// types (the JDK itself is never transpiled).
public record TypeMapper(NameRegistry registry, Diagnostics diagnostics) {
	public String describe(Type type) {
		if (type.isVoidType())
			return "()";
		try {
			ResolvedType ty = type.resolve();
			if (ty != null)
				return describe(ty);
		} catch (RuntimeException | StackOverflowError e) {
			diagnostics.error(
				"Couldn't describe type '%s': %s".formatted(
					type,
					Diagnostics.reason(e)), type);
		}
		// javaparser's own resolution text — one sentence per type, sometimes a whole node
		// dump — has no home in a Rust signature: the report above carries it, the program
		// keeps the marker every other unknown type prints.
		return "/* Java */ %s".formatted(type);
	}

	public String describe(@NonNull ResolvedType ty) {
		if (ty.isPrimitive())
			return switch (ty.asPrimitive()) {
				case BYTE -> "i8";
				case SHORT -> "i16";
				case CHAR -> "u16";
				case INT -> "i32";
				case LONG -> "i64";
				case BOOLEAN -> "bool";
				case FLOAT -> "f32";
				case DOUBLE -> "f64";
			};
		if (ty.isArray())
			return "&[%s]".formatted(describe(ty.asArrayType().getComponentType()));
		if (ty.isReferenceType()) {
			ResolvedReferenceType ref = ty.asReferenceType();
			String id = ref.getId();
			if (registry.nameOf(id) instanceof String name)
				return name;
			return this.describeViaId(id, ref.describe());
		}
		if (ty.isTypeVariable())
			return ty.asTypeVariable().describe();
		throw new UnsupportedOperationException("Unknown ResolvedType " + ty);
	}

	/// D1: the name to write for a resolvable reference type — its bare simple
	/// name (`java.util.Optional` → `Optional`), which the file’s `import`/`use`
	/// statements resolve. Types reached through resolution rather than source
	/// syntax go through describeViaId, which prints the full `java` crate path for
	/// JDK types. Type arguments are added by the caller.
	public String typeName(@NonNull ResolvedReferenceType ref) {
		String qualified = ref.getQualifiedName();
		return qualified.substring(qualified.lastIndexOf('.') + 1);
	}

	/// D-T12-2: true when the target type of an anonymous class is an
	/// interface with exactly one abstract (non-static) method — the
	/// expression prints as a Rust closure.
	public boolean isSam(@Nullable Type type) {
		if (type == null)
			return false;
		try {
			ResolvedType ty = type.resolve();
			if (ty.isReferenceType()) {
				ResolvedReferenceTypeDeclaration decl = ty.asReferenceType()
					.getTypeDeclaration()
					.orElse(null);
				if (decl instanceof ResolvedInterfaceDeclaration iface) {
					// Abstract = declared, not static, not default.
					long abstracts = iface.getDeclaredMethods()
						.stream()
						.filter(m -> !m.isStatic() && !m.isDefaultMethod())
						.count();
					return abstracts == 1;
				}
			}
		} catch (RuntimeException | StackOverflowError t) {
			diagnostics.error(
				"Cannot tell whether this type has a single abstract method: %s".formatted(
					Diagnostics.reason(t)), type);
		}
		return false;
	}

	/// Returns true if a reference type should be printed with a leading `&`
	/// in a method parameter. Primitives are passed by value; every reference type —
	/// JDK classes included — is passed by reference.
	public boolean needsRef(@NonNull ResolvedType ty) {
		return ty.isReferenceType();
	}

	public String describe(@NonNull ResolvedReferenceTypeDeclaration ty) {
		return describeViaId(ty.getId(), ty.getName());
	}

	private String describeViaId(@NonNull String id, String insert) {
		return describeViaId(id, () -> insert);
	}

	private String describeViaId(@NonNull String id, Supplier<String> insert) {
		if (registry.nameOf(id) instanceof String name)
			return name;
		if (isJdk(id))
			// D-JDK: the JDK is not transpiled, a `java` crate mirroring it is assumed, so a
			// JDK binary name already is the path into that crate (java.util.Map.Entry ->
			// java::util::Map::Entry).
			return id.replace(".", "::");
		diagnostics.error("Unknown identifier (not related to type solving) '%s'".formatted(id));
		// D-MSG: the model's one unknown-type marker, the shape `describe(Type)` prints for
		// an unresolvable type. The path is only a guess, kept in Rust syntax the way the
		// D-JDK branch above prints it; the empty comment that used to trail it added no
		// information and made the slot read as a broken comment pair.
		return "/* Java */ %s".formatted(id.replace(".", "::"));
	}

	/// D-JDK: whether a binary name belongs to the JDK (the assumed `java` crate) rather than
	/// to the sources being transpiled.
	public boolean isJdk(@NonNull String id) {
		return id.startsWith("java.") || id.startsWith("javax.");
	}
}
