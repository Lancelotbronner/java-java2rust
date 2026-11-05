package java2rust;

import com.github.javaparser.Position;
import com.github.javaparser.Range;
import com.github.javaparser.ast.CompilationUnit;
import com.github.javaparser.ast.ImportDeclaration;
import com.github.javaparser.ast.Node;
import com.github.javaparser.ast.PackageDeclaration;
import com.github.javaparser.ast.body.*;
import com.github.javaparser.ast.comments.Comment;
import com.github.javaparser.ast.expr.*;
import com.github.javaparser.ast.stmt.ThrowStmt;
import com.github.javaparser.ast.visitor.VoidVisitorAdapter;
import com.github.javaparser.resolution.UnsolvedSymbolException;
import com.github.javaparser.resolution.declarations.ResolvedClassDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedValueDeclaration;
import com.github.javaparser.resolution.types.ResolvedType;
import org.jspecify.annotations.Nullable;

import java.util.ListIterator;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.Optional;
import java.util.Stack;

public class DeclVisitor extends VoidVisitorAdapter<Object> {
	public final JavaTranspiler transpiler;
	private final Stack<RustPackage> modules = new Stack<>();
	private final Stack<RustItem> items = new Stack<>();
	private final Stack<FieldDeclaration> fields = new Stack<>();
	private final Stack<FunctionInfo> functions = new Stack<>();
	private final Map<RustItem, Integer> orphanCursors = new HashMap<>();
	private boolean isMutableScope;
	/// The unit's original source text (for constructs the AST drops).
	private final String source;

	public DeclVisitor(JavaTranspiler transpiler, RustPackage module, String source) {
		this.transpiler = transpiler;
		this.source = source;
		modules.push(module);
	}

	private List<Comment> getParentOrphans(RustItem item) {
		// Record declarations and anonymous classes are not attributed
		// orphans (parity with the old per-class rendering).
		if (item.java instanceof ClassOrInterfaceDeclaration d)
			return d.getOrphanComments();
		if (item.java instanceof EnumDeclaration e)
			return e.getOrphanComments();
		return List.of();
	}

	@Override
	public void visit(AssignExpr n, Object arg) {
		isMutableScope = true;
		n.getTarget().accept(this, arg);
		isMutableScope = false;
		n.getValue().accept(this, arg);
	}

	@Override
	public void visit(UnaryExpr n, Object arg) {
		if (n.getOperator() == UnaryExpr.Operator.POSTFIX_INCREMENT
			|| n.getOperator() == UnaryExpr.Operator.PREFIX_INCREMENT
			|| n.getOperator() == UnaryExpr.Operator.POSTFIX_DECREMENT
			|| n.getOperator() == UnaryExpr.Operator.PREFIX_DECREMENT) {
			isMutableScope = true;
			n.getExpression().accept(this, arg);
			isMutableScope = false;
		} else
			super.visit(n, arg);
	}

	@Override
	public void visit(PackageDeclaration n, Object arg) {
		// A javadoc directly above `package` attaches to the CompilationUnit
		// (not the PackageDeclaration), so consult both comment slots.
		Node root = n.findRootNode();
		Comment unit = root instanceof CompilationUnit cu ? cu.getComment().orElse(null) : null;
		modules.peek().setPackageComment(n.getComment().orElse(null), unit);
		super.visit(n, arg);
	}

	@Override
	public void visit(ClassOrInterfaceDeclaration n, Object arg) {
		RustItem item;
		if (n.isInterface()) {
			item = modules
				.peek()
				.trait(
					n.getNameAsString(),
					n,
					n.resolve().asInterface(),
					RustVisibility.pub(n.isPublic()));
		} else {
			ResolvedClassDeclaration decl = n.resolve().asClass();
			item = modules
				.peek()
				.clazz(
					n.getNameAsString(),
					n,
					decl,
					RustVisibility.pub(n.isPublic()));
			// The composed half (`struct A { base: B, … }`, {@link BaseFieldInfo}) is NOT
			// added here: a superclass declared later in the crate has no {@link RustItem}
			// and no fields yet while its subclass is being visited, so the pass that adds
			// every half runs after preanalyze ({@link JavaTranspiler.composeSupers}).
		}
		transpiler.registry.register(item);

		items.push(item);
		super.visit(n, arg);
		items.pop();
	}

	@Override
	public void visit(AnnotationDeclaration n, Object arg) {
		RustItem item = modules
			.peek()
			.annotation(
				n.getNameAsString(),
				n,
				n.resolve(),
				RustVisibility.pub(n.isPublic()));
		// Without a registered id every use of the type prints the unknown-type marker
		// ({@link TypeMapper.describeViaId}), and the declaration itself printed nothing at all.
		transpiler.registry.register(item);
		// The members are the trait's required methods: javaparser keeps them in
		// {@link AnnotationMemberDeclaration}, which is not a {@link MethodDeclaration}, so
		// {@link visit(MethodDeclaration, Object)} never reaches them.
		for (BodyDeclaration<?> member : n.getMembers())
			if (member instanceof AnnotationMemberDeclaration m)
				item.methods.add(new AnnotationMemberInfo(item, m));
		items.push(item);
		super.visit(n, arg);
		items.pop();
	}

	@Override
	public void visit(ConstructorDeclaration n, Object arg) {
		try {
			ConstructorInfo method = items.peek().constructor(n);
			transpiler.registry.registerName(method.id, method.name);
			functions.push(method);
			super.visit(n, arg);
			functions.pop();
		} catch (Throwable e) {
			transpiler.diagnostics.error("Cannot analyze this constructor: %s".formatted(Diagnostics.reason(e)), n);
			//TODO: push error method.
		}
	}

	@Override
	public void visit(EnumDeclaration n, Object arg) {
		RustItem item = modules.peek().enumeration(n, enumSemicolon(n));
		transpiler.registry.register(item);
		// WS7: enums print as the bare simple name in type positions (D1).
		transpiler.registry.registerName(item.id(), item.name);

		items.push(item);
		super.visit(n, arg);
		items.pop();
	}

	@Override
	public void visit(EnumConstantDeclaration n, Object arg) {
		if (items.peek().java instanceof EnumDeclaration)
			items.peek().info.constant(n.getNameAsString(), n.getArguments());
		super.visit(n, arg);
	}

	/// The JavaParser AST drops the `;` that separates an enum's constants
	/// from its members; recover it from the source text (a `;` before the
	/// next `}` after the last constant).
	private boolean enumSemicolon(EnumDeclaration n) {
		if (source == null || n.getEntries().isEmpty() || !n.getRange().isPresent())
			return false;
		Range range = n.getRange().get();
		int to = Math.min(offset(source, range.end), source.length());
		int from = 0;
		Range entry = n.getEntries().getLast().get().getRange().orElse(null);
		if (entry != null)
			from = Math.min(offset(source, entry.end), to);
		for (int i = from; i < to; i++) {
			char c = source.charAt(i);
			if (c == ';')
				return true;
			if (c == '}')
				return false;
		}
		return false;
	}

	private static int offset(String source, Position p) {
		int off = 0;
		int line = 1;
		for (int i = 0; i < source.length() && line < p.line; i++) {
			if (source.charAt(i) == '\n')
				line++;
			off = i + 1;
		}
		return off + p.column - 1;
	}

	@Override
	public void visit(FieldDeclaration n, Object arg) {
		fields.push(n);
		super.visit(n, arg);
		fields.pop();
	}

	@Override
	public void visit(InitializerDeclaration n, Object arg) {
		try {
			InitInfo method = items.peek().initializer(n);
			functions.push(method);
			super.visit(n, arg);
			functions.pop();
		} catch (Throwable e) {
			transpiler.diagnostics.error("Cannot analyze this initializer: %s".formatted(Diagnostics.reason(e)), n);
			//TODO: push error method.
		}
	}

	@Override
	public void visit(MethodCallExpr n, Object arg) {
		if (functions.isEmpty()) {
			Optional<Node> n1 = n.getParentNode();
			while (n1.isPresent() && !(n1.get() instanceof BodyDeclaration<?>))
				n1 = n1.get().getParentNode();
			if (n1.isEmpty())
				transpiler.diagnostics.error("This call sits outside any declaration, so the call graph cannot record it", n);
			else if (n1.get() instanceof EnumConstantDeclaration decl)
				return; //TODO: Handle enum constant decls
			else
				transpiler.diagnostics.error(
					"This call sits inside %s rather than a function body, so the call graph cannot record it"
						.formatted(n1.map(n2 -> n2.getMetaModel().getTypeName()).orElse("UNKNOWN")),
						n);
			return;
		}
		FunctionInfo function = owner();
		if (function == null)
			return; //TODO: handle lambdas
		try {
			function.calls().addCallee(n, onSelf(n));
		} catch (Throwable e) {
			// An unresolvable call must not abort the body: its field writes
			// would never mark `&mut self`.
			// Same wording as the printer uses for this very call (RustVisitor.visit(MethodCallExpr)
			// — `error` deduplicates by printed form, so an unresolvable call costs one line
			// in the log instead of one per phase.
			// D-DET: and not reported here. javaparser's refusal of an overloaded call
			// follows the JVM's identity-hash order, so the same site refuses on one launch and
			// resolves on the next, and this point cannot judge the call either: names are still
			// being registered, so a member declared later in its own type is invisible (`ArrayUtils.addFirst`
			// calls `insert` below it). The printer owns that line once every name is registered
			// - same wording, and `error` deduplicates by printed form, so a site still costs one
			// line (see {@link RustVisitor}, {@link RustItem.candidates}). A body the printer never
			// prints - a member whose own analysis failed, already reported as such - loses its
			// share of the line.
		}
		super.visit(n, arg);
	}

	/// The method a call or a `this`-based write belongs to: the innermost
	/// method frame, looking through lambda frames — a closure captures the
	/// enclosing `this`, so writing through it mutates that instance.
	private @Nullable FunctionInfo owner() {
		ListIterator<FunctionInfo> frames = functions.listIterator(functions.size());
		while (frames.hasPrevious()) {
			FunctionInfo info = frames.previous();
			if (info != null)
				return info;
		}
		return null;
	}

	/// Marks the enclosing instance mutated (`&self` → `&mut self`).
	private void mutateInstance() {
		FunctionInfo info = owner();
		if (info == null)
			return;
		info.params().mutateSelf();
	}

	/// D-MUT: whether a method call's receiver is this instance: an implied `this`,
	/// an explicit `this`, or a field owned by the enclosing class — a Rust field is
	/// stored by value, so mutating through it mutates `self`. A bare name that
	/// resolves to a local or a parameter is not `self`.
	private boolean onSelf(MethodCallExpr n) {
		Expression scope = n.getScope().orElse(null);
		if (scope == null)
			return true; // an implied `this`
		while (scope != null) {
			if (scope instanceof ThisExpr)
				return true;
			if (scope instanceof SuperExpr)
				return true; // the instance’s composed `base` half
			if (scope instanceof NameExpr name)
				return instanceField(name);
			if (!(scope instanceof FieldAccessExpr access))
				return false;
			scope = access.getScope();
		}
		return false;
	}

	/// Whether a bare name resolves to a field of the enclosing class.
	private boolean instanceField(NameExpr n) {
		try {
			return reachableField(n.resolve());
		} catch (Throwable _) {
			return false;
		}
	}

	/// Whether a resolved field is reachable through `self`: declared by the
	/// enclosing class or held by one of its composed superclasses (a `base` hop
	/// per step up the chain) — writing through either mutates the instance.
	private boolean reachableField(ResolvedValueDeclaration resolved) {
		try {
			if (!resolved.isField())
				return false;
			// A static field is a global, not part of the struct (D-CONST): reading or writing
			// it does not touch the instance, so it neither takes `&mut self` nor makes a
			// receiver of it one.
			if (resolved.asField().isStatic())
				return false;
			RustItem item = items.peek();
			String declaringId = resolved.asField().declaringType().getId();
			if (Objects.equals(item.id(), declaringId))
				return true;
			for (RustItem sup : TypeInfo.supers(item.resolved.asClass(), transpiler))
				if (Objects.equals(sup.id(), declaringId))
					return true;
			return false;
		} catch (Throwable _) {
			return false;
		}
	}

	@Override
	public void visit(MethodDeclaration n, Object arg) {
		try {
			MethodInfo method = items.peek().method(n);
			transpiler.registry.register(method);
			transpiler.registry.registerName(method.id, method.name);
			// Attribute orphan comments that precede this method
			RustItem parent = items.peek();
			List<Comment> orphans = getParentOrphans(parent);
			int cursor = orphanCursors.getOrDefault(parent, 0);
			while (cursor < orphans.size()) {
				Comment orphan = orphans.get(cursor);
				if (!orphan.getRange().isPresent() || !n.getRange().isPresent())
					break;
				if (orphan.getRange().get().isBefore(n.getRange().get())) {
					method.orphans.add(orphan);
					cursor++;
				} else {
					break;
				}
			}
			orphanCursors.put(parent, cursor);
			functions.push(method);
			super.visit(n, arg);
			functions.pop();
		} catch (Throwable e) {
			transpiler.diagnostics.error("Cannot analyze this method: %s".formatted(Diagnostics.reason(e)), n);
			//TODO: push error method.
		}
	}

	@Override
	public void visit(NameExpr n, Object arg) {
		if (!isMutableScope)
			return;
		//TODO: global name metadata? method signature + name
		try {
			ResolvedValueDeclaration resolved = n.resolve();
			if (resolved.isParameter()) {
				FunctionInfo inner = functions.peek();
				RustParam param = inner == null ? null : inner.params().java(n.getNameAsString());
				if (param != null)
					param.isMutable = true;
			}
			if (reachableField(resolved))
				mutateInstance();
		} catch (UnsolvedSymbolException _) {
			//TODO: This name is a type name, like Optional in Optional.map
		}
		super.visit(n, arg);
	}

	@Override
	public void visit(ThisExpr n, Object arg) {
		if (!isMutableScope)
			return;
		//TODO: handle type name
		mutateInstance();
		super.visit(n, arg);
	}

	@Override
	public void visit(ThrowStmt n, Object arg) {
		super.visit(n, arg);
		// No frame: a throw outside a method (a field initializer's
		// lambda, say) has no `thrown(...)` list to record.
		FunctionInfo method = functions.peek();
		if (method == null)
			return;
		try {
			ResolvedType ty = n.getExpression().calculateResolvedType();
			method.thrown().add(ty);
		} catch (Throwable e) {
			transpiler.diagnostics.error("Cannot resolve the thrown expression: %s".formatted(Diagnostics.reason(e)), n);
		}
	}

	@Override
	public void visit(ObjectCreationExpr n, Object arg) {
		if (!n.getAnonymousClassBody().isPresent()) {
			super.visit(n, arg);
			return;
		}
		RustPackage module = modules.peek();
		RustItem item;
		if (transpiler.typeMapper.isSam(n.getType())) {
			// D-T12-2: single abstract method → closure; scratch item so the
			// body's methods do not attach to the enclosing class.
			item = new RustItem("Anon", module, RustVisibility.INFERRED, null, n, null);
		} else {
			item = new RustItem(anonName(), module, RustVisibility.INFERRED, null, n, null);
			module.items().add(item);
			transpiler.registry.register(item);
			n.setData(RustData.ANON_NAME, item.name);
		}
		items.push(item);
		super.visit(n, arg);
		items.pop();
	}

	private int anonCount;

	private String anonName() {
		anonCount++;
		return anonCount == 1 ? "Anon" : "Anon_%d".formatted(anonCount);
	}

	@Override
	public void visit(VariableDeclarator n, Object arg) {
		if (items.isEmpty()) {
			assert false;
			return;
		}
		if (fields.isEmpty()) {
			// Local variable: no field to register, but the initializer may
			// hold an anonymous class (D-T12-2) — still visit it.
			n.getInitializer().ifPresent(e -> e.accept(this, arg));
			return;
		}
		if (fields.peek().isStatic()) {
			StaticInfo field = items.peek().staticField(fields.peek(), n);
			transpiler.registry.registerName(field.id, items.peek().path() + "::" + field.name);
			return;
		}
		FieldInfo field = items.peek().field(n);
		String id = "%s.%s".formatted(items.peek().id(), n.getName());
		transpiler.registry.registerName(id, field.name);
	}

	@Override
	public void visit(LambdaExpr n, Object arg) {
		functions.push(null);
		super.visit(n, arg);
		functions.pop();
	}

	@Override
	public void visit(ImportDeclaration n, Object arg) {
		// We'll be using this for name resolution.
		modules.peek().use(n);
	}

	@Override
	public void visit(RecordDeclaration n, Object arg) {
		RustItem item = modules
			.peek()
			.record(
				n.getNameAsString(),
				n,
				n.resolve().asRecord(),
				RustVisibility.pub(n.isPublic()));
		// An unregistered item prints every use of its type as an unknown-type placeholder:
		// the record renders from its own item, but `NameRegistry.nameOf` has no id for it,
		// so `TypeMapper.describeViaId` reports "Unknown identifier" instead of the path.
		transpiler.registry.register(item);

		// The header components are the record's fields: nothing in the body declares them,
		// so they join `fields` here — components first, then any body declaration (javac rejects
		// an instance field in a record body: "consider replacing field with record component").
		for (Parameter component : n.getParameters())
			item.fields.add(new ComponentFieldInfo(component));

		items.push(item);
		super.visit(n, arg);
		items.pop();
	}
}
