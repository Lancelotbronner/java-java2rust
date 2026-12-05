package java2rust;

import com.github.javaparser.ast.CompilationUnit;
import com.github.javaparser.ast.DataKey;
import com.github.javaparser.ast.Node;
import com.github.javaparser.ast.body.ConstructorDeclaration;
import com.github.javaparser.ast.body.InitializerDeclaration;
import com.github.javaparser.ast.body.MethodDeclaration;
import com.github.javaparser.ast.body.VariableDeclarator;
import org.jspecify.annotations.Nullable;

import java.nio.file.Path;

/// Keys and accessors for the Rust info attached to Java AST nodes.
/// javaparser stores node data in an identity-keyed map, so each kind of
/// data uses one shared {@link DataKey} instance.
public final class RustData {
	public static final DataKey<MethodInfo> METHOD = new DataKey<>() {};
	public static final DataKey<ConstructorInfo> CONSTRUCTOR = new DataKey<>() {};
	public static final DataKey<InitInfo> INITIALIZER = new DataKey<>() {};
	public static final DataKey<FieldInfo> FIELD = new DataKey<>() {};
	public static final DataKey<StaticInfo> STATIC = new DataKey<>() {};
	/// D-T12-2: the name of the top-level struct an anonymous class
	/// creation node flattens to.
	public static final DataKey<String> ANON_NAME = new DataKey<>() {};

	/// The item a declaration node — or an anonymous-class creation node — was made from
	/// ({@link RustItem}), so a node deep inside that declaration's body can say which item
	/// it sits in (see {@link enclosingItem}).
	public static final DataKey<RustItem> ITEM = new DataKey<>() {};

	/// The source file a unit was read from, stored on its
	/// {@link CompilationUnit} so a diagnostic about any node inside the unit can
	/// name the file that node was printed from.
	public static final DataKey<Path> UNIT_PATH = new DataKey<>() {};
	/// The Rust module created for the Java compilation unit.
	public static final DataKey<RustPackage> UNIT_MODULE = new DataKey<>() {};

	/// The item a node sits in: the nearest node up its parent chain that an item was
	/// made from — a class, interface, enum, annotation or anonymous-class declaration.
	public static @Nullable RustItem enclosingItem(Node node) {
		for (Node p = node; p != null; p = p.getParentNode().orElse(null)) {
			RustItem item = p.findData(ITEM).orElse(null);
			if (item != null)
				return item;
		}
		return null;
	}

	public static MethodInfo method(MethodDeclaration node) {
		return node.findData(METHOD).orElse(null);
	}

	public static ConstructorInfo constructor(ConstructorDeclaration node) {
		return node.findData(CONSTRUCTOR).orElse(null);
	}

	public static InitInfo initializer(InitializerDeclaration node) {
		return node.findData(INITIALIZER).orElse(null);
	}

	public static FieldInfo field(VariableDeclarator node) {
		return node.findData(FIELD).orElse(null);
	}

	public static StaticInfo staticField(VariableDeclarator node) {
		return node.findData(STATIC).orElse(null);
	}

	/// The source file of the unit a node belongs to, or null for a node the
	/// transpiler built itself instead of parsing.
	public static @Nullable Path unitPath(Node node) {
		return node.findCompilationUnit()
			.flatMap((CompilationUnit unit) -> unit.findData(UNIT_PATH))
			.orElse(null);
	}

	/// The Rust module created for the Java compilation unit containing this node.
	public static @Nullable RustPackage unitModule(Node node) {
		return node.findCompilationUnit()
			.flatMap((CompilationUnit unit) -> unit.findData(UNIT_MODULE))
			.orElseGet(() -> {
				RustItem item = enclosingItem(node);
				return item == null ? null : item.module;
			});
	}
}
