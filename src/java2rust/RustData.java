package java2rust;

import com.github.javaparser.ast.DataKey;
import com.github.javaparser.ast.body.ConstructorDeclaration;
import com.github.javaparser.ast.body.InitializerDeclaration;
import com.github.javaparser.ast.body.MethodDeclaration;
import com.github.javaparser.ast.body.VariableDeclarator;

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
}
