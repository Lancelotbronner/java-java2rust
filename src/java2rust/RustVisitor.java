package java2rust;

import com.github.javaparser.ast.ArrayCreationLevel;
import com.github.javaparser.ast.Modifier;
import com.github.javaparser.ast.Node;
import com.github.javaparser.ast.body.*;
import com.github.javaparser.ast.comments.*;
import com.github.javaparser.ast.expr.*;
import com.github.javaparser.ast.stmt.*;
import com.github.javaparser.ast.type.*;
import com.github.javaparser.ast.visitor.VoidVisitorAdapter;
import com.github.javaparser.quality.NotNull;
import com.github.javaparser.resolution.UnsolvedSymbolException;
import com.github.javaparser.resolution.declarations.ResolvedMethodDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedValueDeclaration;
import com.github.javaparser.resolution.types.ResolvedType;
import com.github.javaparser.symbolsolver.javaparsermodel.declarations.*;
import com.github.javaparser.symbolsolver.reflectionmodel.ReflectionEnumConstantDeclaration;
import org.apache.commons.lang3.StringUtils;
import org.apache.commons.lang3.Strings;
import org.jspecify.annotations.NonNull;
import org.jspecify.annotations.Nullable;

import java.util.*;
import java.util.stream.Collectors;

import static com.github.javaparser.utils.PositionUtils.sortByBeginPosition;
import static com.github.javaparser.utils.Utils.isNullOrEmpty;
import static java.util.Collections.reverse;

public final class RustVisitor extends VoidVisitorAdapter<Object> {
	public final JavaTranspiler transpiler;
	private final RustPrinter printer = new RustPrinter("\t");
	private final Stack<String> tryBlock = new Stack<>();
	public @Nullable RustItem item;
	public @Nullable FunctionInfo method;
	/// True while printing a value at a site that declares a slice: {@link TypeMapper} maps every
	/// array type to `&[T]`, so an array value landing there prints `&[…; N]` - one `&` per bracket
	/// level, since a slice's element type is the component the model declares a slice of too.
	/// Set by {@link printArguments}, a `return` of a slice-returning function,
	/// {@link visit(AssignExpr)}'s slice-typed members and {@link JavaTranspiler.describe}'s
	/// static/field initializers. A local declaration is the one bare site - that is where D4
	/// prints the `[T; _]` head ({@link arrayDeclaration}) - and a `for` iterable stays bare,
	/// because `&[…]` would make the loop variable a reference.
	boolean sliceSite = false;
	private boolean isVarDeclStmt = true;
	private boolean isMutating = false;
	private boolean lastSwitchEntry = false;
	/// True while printing the initializer of a local array declaration: there {@link visit(ArrayCreationExpr)}
	/// still prints the `: <ty> = ` head, because that is where a reference element type gets its
	/// {@code Option<…>} wrap. Cleared before the values, so a creation nested in them prints its value only.
	private boolean arrayDeclaration = false;

	public RustVisitor(
		JavaTranspiler transpiler
	) {
		this.transpiler = transpiler;
	}

	@Override
	public String toString() {
		return printer.toString();
	}

	public String getSource() {
		return printer.getSource();
	}

	@Override
	public void visit(final ArrayAccessExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		n.getName().accept(this, arg);
		printer.print("[");
		n.getIndex().accept(this, arg);
		printer.print("]");
	}

	@Override
	public void visit(final ArrayCreationExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		// The slice reference belongs to the bracket this visit prints, so the site flag is
		// taken here and handed on to that level ({@link sliceSite}).
		final boolean slice = sliceSite;
		sliceSite = false;
		String type = acceptAndCut(n.getElementType(), arg);
		String typeOrDefaultValue = defaultValue(type);
		if (typeOrDefaultValue.equals("None"))
			type = "Option<" + type + ">";
		List<String> dims = n.getLevels().stream().map(e -> acceptAndCut(e, arg))
			// A level with no dimension is a size the model does not take (D4's `_`), never an empty one.
			.map(e -> e.isEmpty() ? "_" : e).collect(Collectors.toList());

		// An array creation is an expression: its value only, since the site that declares it printed
		// the `<name>: <ty> = ` head already (a field, a static, a call or return argument). The one
		// exception is a local declaration, where {@link visit(VariableDeclarator)} leaves the head to
		// this visit because only here is the element type wrapped in `Option<…>` for reference elements
		// ({@link visit(ArrayType)} does not do that, cf. D4).
		if (arrayDeclaration) {
			arrayDeclaration = false;
			printer.print(": ");
			printer.print(getArrayDeclaration(type, dims));
			printer.print(" = ");
		}

		if (n.getInitializer().isPresent()) {
			// The values carry the size: `new int[]{1, 2}` -> `[1, 2]`. The initializer prints
			// the bracket, so that is the level that takes the `&`.
			sliceSite = slice;
			n.getInitializer().get().accept(this, null);
		} else {
			// Java's default element value, one bracket pair per level: `new int[3]` -> `[0; 3]`,
			// referenced at a slice site: `&[0; 3]`. Only the level that carries the size takes the
			// `&`: a repeated inner level is not context-typed by rustc, so it cannot coerce (`&[&[0;
			// 3]; 2]` is rejected, where the spelled `&[&[0; 3], &[0; 3]]` is accepted - see the
			// multi-dimensional gap in NEXT).
			if (slice)
				printer.print("&");
			printer.print(getArrayDeclaration(typeOrDefaultValue, dims));
		}
	}

	@Override
	public void visit(final ArrayInitializerExpr n, final Object arg) {
		Type t = arg instanceof Type ? (Type) arg : null;
		printJavaComment(n.getComment().orElse(null), arg);
		// A `Type` argument means a local declaration's D4 head, which declares the array
		// form and so takes the value bare; anywhere else the level may sit at a slice site
		// ({@link sliceSite}).
		final boolean slice = sliceSite;
		sliceSite = false;

		if (!isNullOrEmpty(n.getValues())) {
			if (t != null) {
				// D4: the ArrayType renders every level as `[T; _]` — no size
				// is taken from the initializer.
				String type = acceptAndCut(t, arg);
				printer.print(": ");
				printer.print(type);
				printer.print(" = ");
			} else if (slice) {
				printer.print("&");
			}
			printer.print("[");

			int mark = printer.push();
			for (Expression val : n.getValues()) {
				// A slice's element type is the component the model declares a slice of, so a
				// nested array value carries its own `&`: `int[][]{{1, 2}}` -> `&[&[1, 2]]`.
				sliceSite = slice;
				val.accept(this, null);
				printer.update(mark);
				printer.print(", ");
			}
			printer.pop();
			printer.print("]");
		}
	}

	@Override
	public void visit(final AssertStmt n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("assert!(");
		n.getCheck().accept(this, arg);
		if (n.getMessage().isPresent()) {
			printer.print(", ");
			n.getMessage().get().accept(this, arg);
		}
		printer.print(");");
	}

	@Override
	public void visit(final AssignExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		isMutating = true;
		n.getTarget().accept(this, arg);
		isMutating = false;
		printer.print(" %s ".formatted(descriptionOf(n.getOperator())));
		// An array value assigned to a member the model declares as a slice needs the
		// reference too: `self.a = {1, 2}` -> `self.a = &[1, 2];`. See {@link sliceSite}.
		sliceSite = sliceTarget(n.getTarget());
		n.getValue().accept(this, arg);
		sliceSite = false;
	}

	private static String descriptionOf(AssignExpr.Operator op) {
		return switch (op) {
			case ASSIGN -> "=";
			case BINARY_AND -> "&=";
			case BINARY_OR -> "|=";
			case XOR -> "^=";
			case PLUS -> "+=";
			case MINUS -> "-=";
			case REMAINDER -> "%=";
			case DIVIDE -> "/=";
			case MULTIPLY -> "*=";
			case LEFT_SHIFT -> "<<=";
			case SIGNED_RIGHT_SHIFT -> "/* signed */ >>=";
			case UNSIGNED_RIGHT_SHIFT -> "/* unsigned */ >>=";
		};
	}

	/// Whether an array value assigned here lands in a slice: the target resolves to a
	/// field, whose Java array type the model prints as `&[T]` ({@link TypeMapper.describe}).
	/// A local array variable is D4's `[T; _]` and an element assignment (`a[i] = …`) has no
	/// slice to land in, so both stay bare - as does a target the solver cannot answer.
	private boolean sliceTarget(final Expression target) {
		final @Nullable ResolvedValueDeclaration value;
		try {
			value = switch (target) {
				case FieldAccessExpr fa -> fa.resolve();
				case NameExpr ne -> ne.resolve();
				default -> null;
			};
		} catch (RuntimeException | StackOverflowError e) {
			// The target does not resolve: leave the value as printed.
			return false;
		}
		if (value == null || !value.isField())
			return false;
		return value.asField().getType().isArray();
	}

	// Java `+` prints as `+`, also when it concatenates strings: the `java` crate is
	// assumed to declare the matching `Add` operators. D10 rewrote such a chain into
	// `format!(…)`; rolled back, it broke more expressions than it fixed.
	@Override
	public void visit(final BinaryExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		n.getLeft().accept(this, arg);
		printer.print(" %s ".formatted(descriptionOf(n.getOperator())));
		n.getRight().accept(this, arg);
	}

	private static String descriptionOf(BinaryExpr.Operator op) {
		return switch (op) {
			case OR -> "||";
			case AND -> "&&";
			case BINARY_OR -> "|";
			case BINARY_AND -> "&";
			case XOR -> "^";
			case EQUALS -> "==";
			case NOT_EQUALS -> "!=";
			case LESS -> "<";
			case GREATER -> ">";
			case LESS_EQUALS -> "<=";
			case GREATER_EQUALS -> ">=";
			case LEFT_SHIFT -> "<<";
			case SIGNED_RIGHT_SHIFT -> "/* signed */ >>";
			case UNSIGNED_RIGHT_SHIFT -> "/* unsigned */ >>";
			case PLUS -> "+";
			case MINUS -> "-";
			case MULTIPLY -> "*";
			case DIVIDE -> "/";
			case REMAINDER -> "%";
		};
	}

	@Override
	public void visit(final BlockComment n, final Object arg) {
		printer.comment(n.getContent());
		printer.endComment();
		printer.println();
	}

	@Override
	public void visit(final BlockStmt n, final Object arg) {
		printOrphanCommentsBeforeThisChildNode(n);
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("{");
		if (n.getStatements() != null && !n.getStatements().isEmpty()) {
			printer.println();
			printer.indent();
			boolean any = false;
			for (final Statement s : n.getStatements()) {
				int mark = printer.push();
				s.accept(this, arg);
				boolean rendered = !printer.getMark(mark).isEmpty();
				printer.drop();
				if (rendered) {
					printer.println();
					any = true;
				}
			}
			printer.unindent();
			// All statements rendered nothing (e.g. D-T12-1 local class
			// declarations) → the block prints as `{}`.
			if (!any)
				printer.deleteLast(1);
		}
		printOrphanCommentsEnding(n);
		printer.print("}");
	}

	@Override
	public void visit(final BooleanLiteralExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print(String.valueOf(n.getValue()));
	}

	@Override
	public void visit(final BreakStmt n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("break");
		if (n.getLabel().isPresent()) {
			printer.print(" '");
			printer.print(n.getLabel().get().asString());
		}
		printer.print(";");
	}

	@Override
	public void visit(final CastExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		n.getExpression().accept(this, arg);
		printer.print(" as ");
		n.getType().accept(this, arg);
	}

	@Override
	public void visit(final CatchClause n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print(" catch (");
		n.getParameter().accept(this, arg);
		printer.print(") ");
		n.getBody().accept(this, arg);
	}

	@Override
	public void visit(final CharLiteralExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("'");
		printer.print(n.getValue());
		printer.print("'");
	}

	@Override
	public void visit(final ClassExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		// D-JDK: Rust has no class literal, so the assumed `java` crate is assumed to declare
		// this free function — the same contract already stated for `instance_of` and the `Add`
		// operators on `String`. The type argument prints as it would in source syntax (D1),
		// which is what keeps a primitive's alias, a class's simple name and an array's
		// `[T; _]` fragment (a separate item) intact inside the angle brackets.
		printer.print("java::lang::class_of::<");
		n.getType().accept(this, arg);
		printer.print(">()");
	}

	@Override
	public void visit(final ClassOrInterfaceType n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);

		// D1: resolvable types print as their bare simple name, and their type arguments
		// as well — except for a JDK type, whose list is dropped (see
		// printTypeArgsUnlessJdk).
		try {
			ResolvedType ty = n.resolve();
			if (ty != null && ty.isReferenceType()) {
				printer.print(this.transpiler.typeMapper.typeName(ty.asReferenceType()));
				printTypeArgsUnlessJdk(n, ty.asReferenceType().getQualifiedName(), arg);
				return;
			}
		} catch (RuntimeException | StackOverflowError e) {
			// javaparser stores a method reference's left-hand side as a TypeExpr over a ClassOrInterfaceType,
			// so `r::addOrphanComment` puts the *expression* `r` in that type slot: it is never a type,
			// the solver can only fail, and the source-form print below reproduces the reference as
			// written — valid Rust already — so the failed lookup is noise rather than a gap.
			Node typeExpr = n.getParentNode().orElse(null);
			Node reference = typeExpr instanceof TypeExpr ? typeExpr.getParentNode()
				.orElse(null) : null;
			if (!(reference instanceof MethodReferenceExpr))
				transpiler.diagnostics.error(
					"Cannot resolve this type '%s'%s: %s".formatted(
						n.getName().asString(),
						Character.isLowerCase(n.getNameAsString()
							.charAt(0)) ? ", which looks like a variable or a type parameter rather than a type" : "",
						Diagnostics.reason(e)), n);
		}

		// Unresolvable: existing source-form print.
		if (n.getScope().isPresent()) {
			n.getScope().get().accept(this, arg);
			printer.print(".");
		}
		printer.print(n.getName().asString());

		if (n.isUsingDiamondOperator()) {
			printer.print("<>");
		} else {
			if (n.getTypeArguments().isPresent())
				printTypeArgsUnlessJdk(n, n.getNameWithScope(), arg);
		}
	}

	/// The type arguments of a type printed from source syntax: none for a JDK type — the
	/// assumed `java` crate mirrors JDK classes without Rust generic parameters, so
	/// `List<String>` there reads as a comparison (a declared position already prints
	/// `l: java::util::List` for the same reason) — and the source list for a class from
	/// the sources being transpiled, which really does declare a parameter (`pub struct
    /// Box<T>`). The qualified name decides: the resolved one when the solver answered,
	/// the written one ({@link ClassOrInterfaceType.getNameWithScope}) when it did not.
	private void printTypeArgsUnlessJdk(
		final ClassOrInterfaceType n,
		@NonNull String qualified,
		final Object arg
	) {
		if (transpiler.typeMapper.isJdk(qualified) || n.isUsingDiamondOperator())
			return;
		if (n.getTypeArguments().isPresent())
			printTypeArgs(n.getTypeArguments().get(), arg);
	}

	private void printTypeArgs(final List<Type> args, final Object arg) {
		if (!isNullOrEmpty(args)) {
			printer.print("<");
			for (final Iterator<Type> i = args.iterator(); i.hasNext(); ) {
				final Type t = i.next();
				t.accept(this, arg);
				if (i.hasNext()) {
					printer.print(", ");
				}
			}
			printer.print(">");
		}
	}

	@Override
	public void visit(final ConditionalExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("if ");
		n.getCondition().accept(this, arg);
		printer.print(" { ");
		printTernaryBranch(n.getThenExpr(), arg);
		printer.print(" } else { ");
		printTernaryBranch(n.getElseExpr(), arg);
		printer.print(" }");
	}

	/// A ternary branch with side effects: `x++`/`x--` is an expression in Java
	/// (yields the old value), so it is inlined as "capture, mutate, yield the
	/// old value" — `let v = x; x += 1; v` — because Rust's `x += 1` is `()`.
	private void printTernaryBranch(final Expression e, final Object arg) {
		if (e instanceof UnaryExpr ue) {
			final UnaryExpr.Operator op = ue.getOperator();
			if (op == UnaryExpr.Operator.POSTFIX_INCREMENT || op == UnaryExpr.Operator.PREFIX_INCREMENT || op == UnaryExpr.Operator.POSTFIX_DECREMENT || op == UnaryExpr.Operator.PREFIX_DECREMENT) {
				printer.print("let v = ");
				ue.getExpression().accept(this, arg);
				printer.print("; ");
				ue.getExpression().accept(this, arg);
				printer.print(op == UnaryExpr.Operator.POSTFIX_INCREMENT || op == UnaryExpr.Operator.PREFIX_INCREMENT ? " += 1; v" : " -= 1; v");
				return;
			}
		}
		e.accept(this, arg);
	}

	@Override
	public void visit(final ContinueStmt n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("continue");
		if (n.getLabel().isPresent()) {
			printer.print(" '");
			printer.print(n.getLabel().get().asString());
		}
		printer.print(";");
	}

	@Override
	public void visit(final DoStmt n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.println("loop {");
		printer.indent();
		printBodyUnwrapped(n.getBody(), arg);
		printer.print("if !(");
		n.getCondition().accept(this, arg);
		printer.println(") {");
		printer.indent();
		printer.println("break;");
		printer.unindent();
		printer.println("}");
		printer.unindent();
		printer.print("}");
	}

	@Override
	public void visit(final DoubleLiteralExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		String value = n.getValue();
		if (!StringUtils.containsAny(value, '.', 'e', 'E', 'x', 'X'))
			value = value + ".0";
		printer.print(removePlusAndSuffix(value, "D", "d"));
	}

	private String removePlusAndSuffix(String value, CharSequence... searchStrings) {
		if (value.startsWith("+")) {
			value = value.substring(1);
		}
		if (value.startsWith(".")) {
			value = "0" + value;
		}
		if (Strings.CS.endsWithAny(value, searchStrings)) {
			value = value.substring(0, value.length() - 1);
		}
		if (value.endsWith(".")) {
			value = value + "0";
		}
		value = value.replace("d.", ".");
		return value;
	}

	@Override
	public void visit(final EmptyStmt n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print(";");
	}

	@Override
	public void visit(final EnclosedExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("(");
		if (n.getInner() != null)
			n.getInner().accept(this, arg);
		printer.print(")");
	}

	@Override
	public void visit(final ExplicitConstructorInvocationStmt n, final Object arg) {
		final ConstructorInfo ctor = this.method instanceof ConstructorInfo info ? info : null;
		if (ctor != null && ctor.consumed == n)
			// {@link ConstructorInfo.binding} already put this call in the struct literal it
			// builds - the `base` entry for a `super(…)`, the whole value for a `this(…)` - so
			// printing it here would construct the composed half twice.
			return;
		printJavaComment(n.getComment().orElse(null), arg);
		// A constructor prints as `fn new(…) -> <class>`, so both delegation forms are calls
		// of that `new`: neither `this` nor `super` is a Rust name (`super` is a keyword), so
		// neither can be printed. The callee is the class being constructed, named bare like
		// every other construction in the model (`ArrayList::new(…)`, D1).
		final String target = constructorTarget(n);
		if (target != null) {
			printer.print("%s::new".formatted(target));
			if (n.getTypeArguments().isPresent())
				printTypeArgs(n.getTypeArguments().get(), arg);
			printArguments(n.getArguments(), arg);
			printer.print(";");
		} else if (declaresNoSuperclass(n)) {
			// `super(…)` of a class with no `extends` clause constructs `java.lang.Object`,
			// which the model never represents — there is nothing to print.
		} else {
			// `outer.super(…)` needs the enclosing instance the model drops.
			printer.startComment();
			printer.print("ExplicitConstructorInvocationStmt");
			printer.println(n.toString());
			printer.endComment();
		}
	}

	/// The class a delegation statement constructs: the item itself for `this(…)`, the
	/// declared superclass for `super(…)` — the same name the subclass struct and its
	/// `base` field carry. Null when there is no such name (`java.lang.Object`, an
	/// outer-qualified invocation, an item the visitor was not given).
	private @Nullable String constructorTarget(final ExplicitConstructorInvocationStmt n) {
		if (item == null || n.getExpression().isPresent())
			return null;
		if (n.isThis())
			return item.name;
		if (!(item.java instanceof ClassOrInterfaceDeclaration d) || d.getExtendedTypes().isEmpty())
			return null;
		return d.getExtendedTypes().get(0).getName().asString();
	}

	private void printArguments(final List<Expression> args, final Object arg) {
		printer.print("(");
		if (!isNullOrEmpty(args)) {
			for (final Iterator<Expression> i = args.iterator(); i.hasNext(); ) {
				final Expression e = i.next();
				if (e instanceof MethodCallExpr) {
					printer.print("&");
				}
				// A parameter of an array type is declared `&[T]`, so an array value that is a
				// call argument prints as a reference; see {@link sliceSite}.
				sliceSite = e instanceof ArrayCreationExpr || e instanceof ArrayInitializerExpr;
				e.accept(this, arg);
				sliceSite = false;
				if (i.hasNext()) {
					printer.print(", ");
				}
			}
		}
		printer.print(")");
	}

	/// True for the enclosing declaration of a `super(…)` that has no `extends` clause,
	/// i.e. one whose superclass is `java.lang.Object`.
	private boolean declaresNoSuperclass(final ExplicitConstructorInvocationStmt n) {
		return item != null && item.java instanceof ClassOrInterfaceDeclaration d && d.getExtendedTypes()
			.isEmpty();
	}

	@Override
	public void visit(final ExpressionStmt n, final Object arg) {
		printOrphanCommentsBeforeThisChildNode(n);
		printJavaComment(n.getComment().orElse(null), arg);
		n.getExpression().accept(this, arg);
		printer.print(";");
	}

	@Override
	public void visit(final FieldAccessExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);

		String access = ".";
		String name = n.getNameAsString();
		String hops = "";
		// Whether the scope expression must not be printed: a static member reached through a
		// registered type prints that type’s D-PATH plus the member, and that path already names
		// the scope — printing both spliced the crate root into the middle of it
		// (`Strings::crate::org::…::Strings::CS`).
		boolean throughType = false;
		try {
			ResolvedValueDeclaration value = n.resolve();
			boolean isStatic;
			if (value.isField())
				isStatic = value.asField().isStatic();
			else if (value.isVariable())
				isStatic = false;
			else if (value.isEnumConstant())
				isStatic = true;
			else if (value.isTypePattern())
				isStatic = true;
			else if (value.isParameter())
				isStatic = false;
			else if (value.isType())
				isStatic = true;
			else if (value.isMethod())
				isStatic = false;
				//TODO: when there's a way to detect array length, do that and throw an exception on else
			else
				// this is an array `.length` access
				isStatic = false;
			//			else
			//				throw new UnsupportedOperationException(
			//					"Unsupported FieldAccessExpr: Unknown value '%s' (%s)".formatted(
			//						value.getName(),
			//						value));

			access = isStatic ? "::" : ".";
			// `this.field` for a field held by a composed superclass walks its `base` chain.
			if (value.isField() && n.getScope() instanceof ThisExpr)
				hops = "base.".repeat(Math.max(
					0,
					baseDepth(value.asField().declaringType().getId())));

			// A registered static member is keyed by its declaring type (see {@link StaticInfo.id}),
			// never by the member’s own type: that key only matched a static whose type is its
			// declaring type (`Strings.CS`), where the spliced paths came from.
			final @Nullable String declaring = declaringType(value);
			if (isStatic && declaring != null) {
				final @Nullable String path = staticFieldPath(declaring, n.getNameAsString());
				if (path != null) {
					name = path;
					throughType = true;
				}
			}
			// A member that is not a value — a nested type, an enum variant — is reached where this
			// run declared it: member classes flatten to top-level items (D-T12) and an enum prints
			// as its bare name with its constants inside it (D1, WS7), so the Java chain of enclosing
			// types (`A.B.E`, `Help.Column.Overflow`) names a namespace no printed crate has and
			// the raw Java spelling (`FIRST`) a variant that was never declared.
			if (!throughType) {
				final @Nullable String found = memberTypePath(value, n.getNameAsString());
				if (found != null) {
					name = found;
					throughType = true;
				}
			}
		} catch (UnsolvedSymbolException _) {
			// Assume it's a local type instead
			try {
				ResolvedType scope = n.getScope().calculateResolvedType();
				access = "::";
				// A member reached through a type that is not a value: a nested class or the enum
				// whose constant follows it (`ParseResult.GroupValidationResult.Type.FAILURE_PRESENT`,
				// `Help.Column.Overflow.WRAP`). Its registered path already names the scope.
				// Static-aware: a static *field* of that type is a const or a module-level
				// global (D-CONST), not a member hanging off the type's own path. A member that is
				// not a field is reached where it is declared instead — see
				// {@link typeMemberPath}.
				final @Nullable String field = staticFieldPath(scope.describe(), name);
				final @Nullable String path = field != null ? field : typeMemberPath(
					scope.describe(),
					name);
				if (path != null) {
					name = path;
					throughType = true;
				}
			} catch (RuntimeException | StackOverflowError e) {
				transpiler.diagnostics.error(
					"Cannot resolve this scoped name '%s': %s".formatted(
						name,
						Diagnostics.reason(e)), n);
			}
		} catch (RuntimeException | StackOverflowError e) {
			transpiler.diagnostics.error(
				"Cannot resolve this field access '%s': %s".formatted(name, Diagnostics.reason(e)),
				n);
		}

		if (throughType) {
			// The registered name is the whole path: no scope, no separator in front of it.
			printer.print(name);
		} else {
			n.getScope().accept(this, arg);
			printer.print(access + hops + name);
		}
	}

	@Override
	public void visit(final ForEachStmt n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("for ");
		this.isVarDeclStmt = false;
		n.getVariable().accept(this, arg);
		this.isVarDeclStmt = true;
		printer.print(" in ");
		n.getIterable().accept(this, arg);
		printer.print(" ");
		encapsulateIfNotBlock(n.getBody(), arg);
	}

	@Override
	public void visit(final ForStmt n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		final List<Expression> init = n.getInitialization();
		final Optional<Expression> compare = n.getCompare();
		final List<Expression> update = n.getUpdate();
		final boolean hasInit = init != null && !init.isEmpty();
		final boolean hasUpdate = update != null && !update.isEmpty();

		// Range iterator: for (int i = lo; i < hi; i++)  ->  for i in lo..hi { body }
		//                 for (int i = hi; i > lo; i--)  ->  for i in (lo+1)..(hi+1).rev() { body }
		if (hasInit && init.size() == 1 && hasUpdate && update.size() == 1 && compare.isPresent() && init.get(
			0) instanceof VariableDeclarationExpr vde && vde.getVariables().size() == 1) {
			final VariableDeclarator var = vde.getVariables().get(0);
			final String varName = var.getName().asString();
			final Expression initValue = var.getInitializer().orElse(null);
			final Expression cmp = compare.get();
			final Expression upd = update.get(0);
			if (initValue != null && cmp instanceof BinaryExpr be && isNameExpr(
				be.getLeft(),
				varName)) {
				if (be.getOperator() == BinaryExpr.Operator.LESS && isIncrementOf(upd, varName)) {
					printer.print("for " + varName + " in ");
					initValue.accept(this, arg);
					printer.print("..");
					be.getRight().accept(this, arg);
					printer.print(" ");
					encapsulateIfNotBlock(n.getBody(), arg);
					return;
				}
				if (be.getOperator() == BinaryExpr.Operator.GREATER && isDecrementOf(
					upd,
					varName)) {
					printer.print("for " + varName + " in ((" + be.getRight() + " + 1)..(" + initValue + " + 1)).rev() ");
					encapsulateIfNotBlock(n.getBody(), arg);
					return;
				}
			}
		}

		// Infinite: for (;;)  ->  loop { body }
		if (!hasInit && compare.isEmpty() && !hasUpdate) {
			printer.print("loop ");
			encapsulateIfNotBlock(n.getBody(), arg);
			return;
		}

		// Fallback: { <init>; while <cond> { <body>; <update>; } }
		printer.println("{");
		printer.indent();
		if (hasInit) {
			isMutating = true;
			for (final Expression e : init) {
				e.accept(this, arg);
				printer.println(";");
			}
			isMutating = false;
		}
		if (compare.isPresent()) {
			printer.print("while ");
			compare.get().accept(this, arg);
		} else {
			printer.print("loop");
		}
		printer.println(" {");
		printer.indent();
		printBodyUnwrapped(n.getBody(), arg);
		if (hasUpdate)
			for (final Expression e : update) {
				e.accept(this, arg);
				printer.println(";");
			}
		printer.unindent();
		printer.println("}");
		printer.unindent();
		printer.print("}");
	}

	boolean isNameExpr(final Expression e, final String varName) {
		return e instanceof NameExpr ne && ne.getNameAsString().equals(varName);
	}

	boolean isIncrementOf(final Expression e, final String varName) {
		return e instanceof UnaryExpr ue && (ue.getOperator() == UnaryExpr.Operator.POSTFIX_INCREMENT || ue.getOperator() == UnaryExpr.Operator.PREFIX_INCREMENT) && isNameExpr(
			ue.getExpression(),
			varName);
	}

	boolean isDecrementOf(final Expression e, final String varName) {
		return e instanceof UnaryExpr ue && (ue.getOperator() == UnaryExpr.Operator.POSTFIX_DECREMENT || ue.getOperator() == UnaryExpr.Operator.PREFIX_DECREMENT) && isNameExpr(
			ue.getExpression(),
			varName);
	}

	@Override
	public void visit(final IfStmt n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("if ");
		n.getCondition().accept(this, arg);
		final boolean thenBlock = n.getThenStmt() instanceof BlockStmt;
		if (thenBlock) // block statement should start on the same line
			printer.print(" ");
		else {
			printer.println(" {");
			printer.indent();
		}
		n.getThenStmt().accept(this, arg);
		if (!thenBlock) {
			printer.unindent();
			printer.println();
			printer.print("}");
		}
		if (n.getElseStmt().isPresent()) {
			if (thenBlock)
				printer.print(" ");
			final boolean elseIf = n.getElseStmt().get() instanceof IfStmt;
			final boolean elseBlock = n.getElseStmt().get() instanceof BlockStmt;
			if (elseIf || elseBlock) // put chained if and start of block statement on a same level
				printer.print("else ");
			else {
				printer.print("else {");
				printer.indent();
			}
			n.getElseStmt().get().accept(this, arg);
			if (!(elseIf || elseBlock)) {
				printer.unindent();
				printer.println();
				printer.print("}");
			}
		}
	}

	@Override
	public void visit(final InstanceOfExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		// D-JDK: Rust has no `instanceof`, so the assumed `java` crate is assumed to declare
		// this free function — the same contract already stated for the `Add` operators on
		// `String`. The operand sits in the call's own parentheses, so a compound expression
		// stays one argument; the type prints as it would in source syntax (D1).
		printer.print("java::lang::instance_of::<");
		n.getType().accept(this, arg);
		printer.print(">(");
		n.getExpression().accept(this, arg);
		printer.print(")");
	}

	@Override
	public void visit(final IntegerLiteralExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print(removePlusAndSuffix(n.getValue()));
	}

	@Override
	public void visit(TraditionalJavadocComment n, Object arg) {
		printer.startComment();
		printer.print("TraditionalJavadocComment");
		printer.println(n.toString());
		printer.endComment();
	}

	@Override
	public void visit(final LabeledStmt n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("'");
		printer.print(n.getLabel().asString());
		printer.print(": ");
		n.getStatement().accept(this, arg);
	}

	@Override
	public void visit(final LineComment n, final Object arg) {
		printer.print("//");
		String tmp = n.getContent();
		tmp = tmp.replace('\r', ' ');
		tmp = tmp.replace('\n', ' ');
		printer.println(tmp);
	}

	@Override
	public void visit(final LongLiteralExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print(removePlusAndSuffix(n.getValue(), "l", "L"));
	}

	@Override
	public void visit(final MethodCallExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);

		String access = ".";
		String name = n.getNameAsString();
		String scope = null;
		Set<ResolvedType> thrown = null;
		boolean isVoid = false;
		boolean isWithinTry = !tryBlock.isEmpty();
		boolean staticCall = false;
		try {
			ResolvedMethodDeclaration resolved = n.resolve();
			staticCall = resolved.isStatic();
			access = resolved.isStatic() ? "::" : ".";
			name = this.transpiler.registry.nameOf(resolved.getQualifiedSignature(), name);
			isVoid = resolved.getReturnType().isVoid();

			FunctionInfo method = this.transpiler.registry.method(resolved);
			if (method != null && !method.thrown().isEmpty())
				thrown = method.thrown();
			if (method != null)
				isMutating = method.params().isMutSelf();

			if (n.getScope().isEmpty())
				scope = resolved.isStatic() ? transpiler.typeMapper.describe(resolved.declaringType()) : receiver();
		} catch (RuntimeException | StackOverflowError e) {
			// D-DET: javaparser refusing an overloaded call is not a fact about this run -
			// its candidate walk follows the JVM's identity-hash order, so the same site refuses
			// on one launch and resolves on the next, and stderr.log is tracked beside the crates
			// it came from. The report belongs to a call this run cannot name either: nothing is
			// registered under that name and arity in the receiver's type and its supertypes (see
			// {@link candidates}).
			if (candidates(n).isEmpty())
				transpiler.diagnostics.error(
					"Cannot resolve this call of '%s' (%d argument(s)): %s".formatted(
						n.getNameAsString(),
						n.getArguments().size(),
						Diagnostics.reason(e)), n);
			// Unresolved call: fall back to the raw name through the same
			// snake_case/keyword path as resolved names.
			name = toSnakeIfNecessary(name);
			// The failed resolution still knows its scope: a scope that names a type
			// makes this a static call, which prints the way a resolved one does (D2) — the
			// type stripped to its simple name, then `::`. A variable's scope resolves to
			// its declared type, whose name is not the scope's own, so an instance call keeps
			// the dot.
			if (n.getScope().isPresent())
				try {
					String dotted = fullDottedName(n.getScope().get());
					ResolvedType named = n.getScope().get().calculateResolvedType();
					String qualified = named.isReferenceType() ? named.asReferenceType()
						.getQualifiedName() : "";
					String last = dotted == null ? "" : dotted.substring(dotted.lastIndexOf('.') + 1);
					if (!last.isEmpty() && (qualified.equals(dotted) || qualified.endsWith("." + last))) {
						staticCall = true;
						access = "::";
					}
				} catch (RuntimeException | StackOverflowError _) {
					// The scope does not resolve either: leave the call as it printed.
				}
			else
				// No scope at all: the receiver comes from the member the call sits in - a static
				// one calls its declaring type (the D-PATH path a resolved static call reads off
				// `resolved.declaringType()`), an instance one calls through `self.`. The declaring
				// class is the method's own item, not the struct being printed: an `impl <super> for
				// <sub>` re-render moves `self`, not where a static method lives. With neither,
				// print the call bare - a stray `.member(...)` is what this fallback left.
				if (method == null)
					access = "";
				else {
					staticCall = method.isStatic();
					scope = staticCall ? typeReceiver(method.item()) : receiver();
					if (scope == null) {
						staticCall = false;
						access = "";
					} else
						access = staticCall ? "::" : ".";
				}
		}

		// D-DET: the `?` below is decided by what this run registered for the call rather
		// than by javaparser's tie-break, so it stops moving between launches (see
		// {@link propagates}). Where nothing is registered under that name and arity - a JDK
		// or dependency receiver - javaparser's answer is kept.
		thrown = propagates(n, thrown);

		if (isWithinTry && thrown != null)
			printer.print(isVoid ? "if let Err(e) = " : "match ");

		// D2: a static call's explicit scope is the type it's declared on —
		// strip it to the simple name (`java.util.List::of` → `List::of`).
		if (n.getScope().isPresent() && staticCall)
			printTypeScope(n.getScope().get(), arg);
		else
			printScope(n.getScope().orElse(null), arg);
		isMutating = false;

		if (n.getTypeArguments().isPresent())
			printTypeArgs(n.getTypeArguments().get(), arg);

		if (scope != null)
			printer.print(scope);

		printer.print(access + name);
		printArguments(n.getArguments(), arg);

		if (!isWithinTry && thrown != null)
			printer.print("?");

		if (!isWithinTry || thrown == null)
			return;
		printer.println(" {");
		printer.indent();

		if (isVoid) {
			printer.println("return Err(e);");
		} else {
			String ret = tryBlock.isEmpty() ? "return" : "break %s".formatted(tryBlock.peek());
			printer.println("Err(e) => %s Err(e),".formatted(ret));
			printer.println("Ok(s) => s,");
		}

		printer.unindent();
		printer.print("}");
	}

	@Override
	public void visit(final NameExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		String name = toSnakeIfNecessary(n.getNameAsString());
		boolean error = false;

		try {
			ResolvedValueDeclaration resolved = n.resolve();
			if (resolved.isField() && resolved.asField().isStatic()) {
				// A static field is not part of the struct: it is a `const` inside the item's
				// `impl` block or a module-level `static` beside it (D-CONST), so it is reached
				// through that path — never through `self.`, which the enclosing member may not
				// even have (a static method's body).
				// The lookup takes the Java name: a static is declared under it (see
				// {@link StaticInfo#name}), so matching and printing that spelling is what keeps
				// a camelCase static's reference equal to its own declaration.
				final @Nullable String path = staticFieldPath(
					resolved.asField()
						.declaringType()
						.getId(), n.getNameAsString());
				if (path == null)
					printer.print(name);
				else
					printer.print(path);
			} else if (resolved.isField() && item != null) {
				// The enclosing class's own field prints as `self.`, one inherited through
				// the composed superclass as `self.base.` (one `base.` per hop — D7
				// rollback); a field of an unrelated class stays bare (D-T12-1).
				int depth = baseDepth(resolved.asField().declaringType().getId());
				if (depth >= 0) {
					printer.print(receiver() + ".");
					printer.print("base.".repeat(depth));
				}
				printer.print(name);
			} else if (resolved instanceof JavaParserEnumConstantDeclaration || resolved instanceof ReflectionEnumConstantDeclaration) {
				// WS7: enum constants print as `<Enum>::<Variant>` (Color::Red).
				printEnumConstant(resolved);
			} else if (resolved instanceof JavaParserParameterDeclaration java) {
				// `method` is null when the expression is printed outside a method body (a
				// field or `const` initializer): there is no signature to match the
				// parameter against, so it keeps its bare name.
				RustParam param = this.method == null ? null : this.method.params()
					.java(java.getWrappedNode());
				if (param != null) {
					if (this.isMutating)
						param.isMutable = true;
					printer.print(param.name);
				} else {
					Node parent = java.getWrappedNode().getParentNode().orElse(null);
					// A catch clause's parameter is bound by the `Err(<name> @ <Type>)` arm the try
					// prints (see visit(TryStmt)) and a lambda's by its own parameter list: both are
					// in scope in the printed body without being part of the signature.
					if (parent instanceof LambdaExpr || parent instanceof CatchClause) {} else if (this.method != null) {
						//TODO: This may happen in sub-method declarations such as anonymous classes, use a method stack instead.
						transpiler.diagnostics.error(
							"'%s' is a parameter of another declaration: this body sits in a nested one the printed signature does not cover".formatted(
								java.getWrappedNode().getNameAsString()),
							n);
					}
					printer.print(name);
				}
			} else if (resolved instanceof JavaParserVariableDeclaration || resolved instanceof JavaParserFieldDeclaration || resolved instanceof JavaParserTypePatternDeclaration) {
				//TODO: Get their values and add later
				// A pattern variable (`o instanceof String s`) has nowhere to be bound by the printed
				// type-only test, so its uses print bare like a local's: the real gap is the pattern
				// print itself, not something to report once per use.
				printer.print(name);
			} else {
				transpiler.diagnostics.error(
					"resolved to %s, a kind of declaration the printer does not handle (its type: %s)".formatted(
						resolved.getClass().getSimpleName(),
						resolved.getType()),
					n);
				error = true;
			}
		} catch (UnsolvedSymbolException e) {
			//TODO: Check that this name actually resolves to a type first
			printer.print(name);
		} catch (RuntimeException | StackOverflowError t) {
			transpiler.diagnostics.error(
				"Cannot resolve this name '%s': %s".formatted(
					name,
					Diagnostics.reason(t)), n);
			error = true;
		}

		if (error)
			printer.print(name);

		printOrphanCommentsEnding(n);
	}

	@Override
	public void visit(final NullLiteralExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("null");
	}

	@Override
	public void visit(final ObjectCreationExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		// D-T12-2: a single-abstract-method anonymous class prints as a
		// closure, not a `::new`.
		if (n.getAnonymousClassBody().isPresent() && transpiler.typeMapper.isSam(n.getType())) {
			printAnonClosure(n, arg);
			return;
		}
		if (n.getScope().isPresent()) {
			// D2: the scope of `new X(...)` is the declaring type — strip it
			// to the simple name.
			printTypeScope(n.getScope().get(), arg);
			printer.print(".");
		}


		if (n.getTypeArguments().isPresent()) {
			printTypeArgs(n.getTypeArguments().get(), arg);
			if (!isNullOrEmpty(n.getTypeArguments().get())) {
				printer.print(" ");
			}
		}

		if (n.getAnonymousClassBody().isPresent()) {
			// D-T12-2: the body is a top-level `struct Anon` (JavaPreanalyzer).
			printer.print(n.findData(RustData.ANON_NAME).orElse("Anon"));
		} else {
			n.getType().accept(this, arg);
		}
		printer.print("::new");

		printArguments(n.getArguments(), arg);
	}

	@Override
	public void visit(final Parameter n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		n.getModifiers().accept(this, arg);
		if (n.isVarArgs())
			printer.comment("... ");
		printer.endComment();

		n.getName().accept(this, arg);

		if (n.getType().isUnknownType())
			return;

		printer.print(": ");
		if (n.getType().isReferenceType())
			printer.print("&");
		n.getType().accept(this, arg);
	}

	@Override
	public void visit(final PrimitiveType n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print(descriptionOf(n.getType()));
	}

	public static String descriptionOf(PrimitiveType.Primitive primitive) {
		return switch (primitive) {
			case BOOLEAN -> "bool";
			case BYTE -> "i8";
			case CHAR -> "char";
			case DOUBLE -> "f64";
			case FLOAT -> "f32";
			case INT -> "i32";
			case LONG -> "i64";
			case SHORT -> "i16";
		};
	}

	@Override
	public void visit(Name n, Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		if (n.getQualifier().isPresent()) {
			n.getQualifier().get().accept(this, arg);
			printer.print("::");
		}
		printer.print(n.getIdentifier());
		printOrphanCommentsEnding(n);
	}

	@Override
	public void visit(SimpleName n, Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print(toSnakeIfNecessary(n.getIdentifier()));
	}

	@Override
	public void visit(ArrayType n, Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);

		// D4: every array level prints as a fixed-size array with size `_`,
		// one `[T; _]` pair per level (`int[][]` -> `[[i32; _]; _]`).
		for (int i = 0; i < n.getArrayLevel(); i++)
			printer.print("[");
		n.getElementType().accept(this, arg);
		for (int i = 0; i < n.getArrayLevel(); i++)
			printer.print("; _]");
	}

	@Override
	public void visit(ArrayCreationLevel n, Object arg) {
		super.visit(n, arg);
	}

	@Override
	public void visit(final IntersectionType n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		boolean isFirst = true;
		for (ReferenceType element : n.getElements()) {
			element.accept(this, arg);
			if (isFirst) {
				isFirst = false;
			} else {
				printer.print(" & ");
			}
		}
	}

	@Override
	public void visit(final UnionType n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		// Patterns cannot contain a bare `A | B` (that is Rust's `or` only in
		// patterns when parenthesized), so emit a parenthesized or-pattern.
		printer.print("(");
		boolean isFirst = true;
		for (ReferenceType element : n.getElements()) {
			if (isFirst) {
				isFirst = false;
			} else {
				printer.print(" | ");
			}
			element.accept(this, arg);
		}
		printer.print(")");
	}

	@Override
	public void visit(final ReturnStmt n, final Object arg) {
		//TODO: get method associated to this return, ensure the return expression matches the return type
		// The final expression is either `Ok(EXPR)`, `EXPR`, or `EXPR.into()`
		printJavaComment(n.getComment().orElse(null), arg);
		// WS7: `return Enum::Variant;` prints without the `;`
		// (canConvertEnumWithMethodsToRust pin).
		final boolean enumReturn = isEnumConstant(n.getExpression().orElse(null));
		// D13: `return null` has no Rust equivalent → unimplemented!();
		if (n.getExpression().isPresent() && n.getExpression().get().isNullLiteralExpr()) {
			printer.print("unimplemented!()");
		} else {
			// D8: a switch expression in tail position is a bare `match`, no
			// `return`. EXCEPTION: when the match contains a `yield` the
			// `return match …;` form is kept (see SwitchTest.canConvertYieldToRust).
			if (n.getExpression().isPresent() && n.getExpression().get() instanceof SwitchExpr se) {
				final boolean hasYield = !se.findAll(YieldStmt.class).isEmpty();
				final boolean hasPatterns = se.getEntries()
					.stream()
					.flatMap(e -> e.getLabels().stream())
					.anyMatch(l -> l.isTypePatternExpr() || l.isRecordPatternExpr());
				if (hasPatterns) {
					// Pattern-arm pins (PatternSwitchTest) predate D8 and pin the
					// classic same-level `return match …;` form — keep it.
					printer.print("return ");
					se.accept(this, arg);
					printer.print(";");
					return;
				}
				printTailMatch(se, arg, hasYield);
				if (hasYield)
					printer.print(";");
				return;
			}
			printer.print("return");
			if (n.getExpression().isPresent()) {
				printer.print(" ");
				//				if (idTracker.hasThrows()) {
				//					printer.print("Ok(");
				//				}
				// A slice-returning function takes `&[…; N]`; the flag only matters to the array
				// visitors, so it is set here and cleared again for what follows.
				sliceSite = sliceReturn();
				n.getExpression().get().accept(this, arg);
				sliceSite = false;
				//				if (idTracker.hasThrows()) {
				//					printer.print(")");
				//				}
			} else if (valuelessReturn(n))
				// A bare `return;` in a constructor hands back the value under construction,
				// named {@link ConstructorInfo.RECEIVER}.
				printer.print(" " + receiver());
		}
		if (!enumReturn)
			printer.print(";");
	}

	/// True when the expression is a bare name resolving to an enum constant.
	private static boolean isEnumConstant(@Nullable Expression e) {
		if (e == null || !e.isNameExpr())
			return false;
		try {
			return e.asNameExpr().resolve().isEnumConstant();
		} catch (RuntimeException | StackOverflowError t) {
			return false;
		}
	}

	/// Prints a tail-position switch expression as `match …` (arms indented
	/// one level), with a `return` prefix only when `withReturn`.
	private void printTailMatch(final SwitchExpr se, final Object arg, final boolean withReturn) {
		if (withReturn)
			printer.print("return ");
		printer.print("match ");
		se.getSelector().accept(this, arg);
		printer.println(" {");
		printer.indent();
		final int size = se.getEntries().size();
		for (int i = 0; i < size; i++) {
			this.lastSwitchEntry = (i == size - 1);
			se.getEntries().get(i).accept(this, arg);
		}
		printer.unindent();
		printer.print("}");
	}

	/// Whether a `return` here hands back a slice: the rendered return type of the member
	/// ({@link FunctionInfo.returnType}, which carries the ` -> ` prefix) names one. Void and
	/// the thrown-comment form of it have no arrow, so they read as false.
	private boolean sliceReturn() {
		final String type = this.method != null ? this.method.returnType : null;
		if (type == null)
			return false;
		final int arrow = type.lastIndexOf("-> ");
		return arrow >= 0 && type.substring(arrow + 3).startsWith("&[");
	}

	/// Whether a `return;` here belongs to a constructor, which must yield the value it is
	/// building. Walking out to the constructor declaration - stopping at an inner function
	/// first, whose `return;` still belongs to a `-> ()` - keeps a lambda's or an anonymous
	/// class's bare return bare.
	private boolean valuelessReturn(final ReturnStmt n) {
		if (n.getExpression().isPresent())
			return false;
		final ConstructorInfo ctor = this.method instanceof ConstructorInfo info ? info : null;
		if (ctor == null)
			return false;
		for (Node parent = n.getParentNode()
			.orElse(null); parent != null; parent = parent.getParentNode().orElse(null)) {
			if (parent == ctor.java)
				return true;
			if (parent instanceof LambdaExpr || parent instanceof ObjectCreationExpr || parent instanceof MethodDeclaration || parent instanceof InitializerDeclaration)
				return false;
		}
		return false;
	}

	@Override
	public void visit(final StringLiteralExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("\"");
		printer.print(n.getValue());
		printer.print("\"");
	}

	@Override
	public void visit(final SuperExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		// D7 composes a subclass as `base: <superclass>` and an inherited field already prints
		// through that chain (`self.base.x`), so the superclass receiver of a call is that field:
		// `self.base.m(…)` selects the superclass’s own implementation (`impl <Super> { fn m }`),
		// never the subclass’s override — which is what Java’s `super.` dispatch means. `<Super>::m(self)`
		// would instead select the hierarchy-trait block `impl <Super> for <Sub>`, which holds the
		// override, so it recurses. The optional type name of `<Type>.super.<member>` (an outer
		// instance, an interface hop) is dropped, as the outer instance of `outer.super(…)` there is.
		printer.print(receiver() + ".base");
	}

	@Override
	public void visit(final SwitchEntry n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);

		if (n.getLabels().isNonEmpty()) {
			n.getLabels().getFirst().orElseThrow().accept(this, arg);
			n.getLabels().stream().skip(1).forEach(label -> {
				printer.print(" | ");
				label.accept(this, arg);
			});
		}

		if (n.isDefault())
			printer.print("_");

		if (n.getGuard().isPresent()) {
			printer.print(" if ");
			n.getGuard().get().accept(this, arg);
		}

		printer.print(" => ");

		// Arrow cases with a block body arrive wrapped in a single BlockStmt.
		final List<Statement> stmts = (n.getStatements().size() == 1 && n.getStatements()
			.get(0) instanceof BlockStmt b) ? b.getStatements() : n.getStatements();
		final boolean isLast = this.lastSwitchEntry;

		// Single return / expression statement -> value form
		if (stmts.size() == 1) {
			final Statement first = stmts.get(0);
			if (first instanceof ReturnStmt rs) {
				if (rs.getExpression().isPresent())
					rs.getExpression().get().accept(this, arg);
				printer.println(",");
				return;
			}
			if (first instanceof ExpressionStmt es) {
				es.getExpression().accept(this, arg);
				printer.println(",");
				return;
			}
		}

		// Case body starting with `yield` → value form (statements after
		// `yield` are dead code).
		if (!stmts.isEmpty() && stmts.get(0) instanceof YieldStmt) {
			stmts.get(0).accept(this, arg);
			printer.println(",");
			return;
		}

		// Block form (drop unlabeled break)
		printer.println("{");
		printer.indent();
		for (final Statement s : stmts) {
			if (s instanceof BreakStmt bs && bs.getLabel().isEmpty())
				continue;
			s.accept(this, arg);
			printer.println();
		}
		printer.unindent();
		printer.println(isLast ? "}" : "},");
	}

	@Override
	public void visit(final SwitchStmt n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("match ");
		n.getSelector().accept(this, arg);
		printer.println(" {");
		if (n.getEntries() != null) {
			printer.indent();
			final int size = n.getEntries().size();
			for (int i = 0; i < size; i++) {
				this.lastSwitchEntry = (i == size - 1);
				n.getEntries().get(i).accept(this, arg);
			}
			printer.unindent();
		}
		printer.print("}");
	}

	@Override
	public void visit(final SynchronizedStmt n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("synchronized (");
		n.getExpression().accept(this, arg);
		printer.print(") ");
		n.getBody().accept(this, arg);
	}

	@Override
	public void visit(final ThisExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		if (n.getTypeName().isPresent()) {
			n.getTypeName().get().accept(this, arg);
		} else {
			printer.print(receiver());
			//			if (idTracker.isOutsideConstructor())
			//				printer.print("self");
			//			else {
			//				printer.print("let ");
			//			}
		}
	}

	@Override
	public void visit(final ThrowStmt n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print(tryBlock.isEmpty() ? "return " : "break %s ".formatted(tryBlock.pop()));
		printer.print("Err(");
		n.getExpression().accept(this, arg);
		printer.print(");");
	}

	@Override
	public void visit(final TryStmt n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);

		String label = "'try%s".formatted(tryBlock.size());
		String result = "r%s".formatted(tryBlock.size());
		tryBlock.push(label);
		printer.println("let %s = %s: {".formatted(result, label));
		printer.indent();

		if (!n.getResources().isEmpty()) {
			//TODO: review using resources and ensuring they're dropped at the end of this block?
			// WS4: resources are a BLOCK (one `let` per resource), not a
			// parenthesized expression, so the resources drop at the block end.
			printer.print("{ ");
			Iterator<Expression> resources = n.getResources().iterator();
			while (resources.hasNext()) {
				printResource(resources.next().asVariableDeclarationExpr(), arg);
				printer.print(";");
				if (resources.hasNext())
					printer.println();
			}
			printer.print(" ");
		}

		final boolean hasResources = !n.getResources().isEmpty();
		final Iterator<Statement> bodyStmts = n.getTryBlock().getStatements().iterator();
		while (bodyStmts.hasNext()) {
			bodyStmts.next().accept(this, arg);
			// With resources the try body shares the resource block; close
			// the block on the last statement's line.
			if (hasResources && !bodyStmts.hasNext()) {
				printer.print(" }");
				printer.println();
			} else {
				printer.println();
			}
		}
		if (hasResources && n.getTryBlock().getStatements().isEmpty())
			printer.println("}");
		printer.println("break %s Ok(());".formatted(label));
		printer.unindent();
		printer.println("};");

		if (n.getCatchClauses() != null) {
			printer.println("match %s {".formatted(result));
			printer.indent();
			for (final CatchClause c : n.getCatchClauses()) {
				// The arm is what binds the exception, so it takes the Java catch parameter's own
				// name: a hardcoded `e` left every body that names its parameter differently
				// referring to a name the generated code never declares.
				final String name = toSnakeIfNecessary(c.getParameter().getNameAsString());
				printer.print("Err(%s) ".formatted(name));
				printCatchFilter(c.getParameter().getType(), name, arg);
				printer.print(" => ");
				c.getBody().accept(this, arg);
				printer.println(",");
			}
			// WS4: the catch-all swallows (no `Err(e)?` rethrow arm). A Java
			// `return` in the last catch clause / try body is re-emitted in the
			// `Err(_)` / `Ok(_)` arms so every arm diverges
			// (canConvertMultiCatchOrSyntaxToRust).
			final ReturnStmt catchReturn = n.getCatchClauses()
				.isEmpty() ? null : lastReturn(n.getCatchClauses()
				.get(n.getCatchClauses().size() - 1)
				.getBody()
				.getStatements());
			if (catchReturn != null) {
				printer.println("Err(_) => {");
				printer.indent();
				catchReturn.accept(this, arg);
				printer.println();
				printer.unindent();
				printer.println("},");
			} else {
				printer.println("Err(_) => (),");
			}
			final ReturnStmt tryReturn = lastReturn(n.getTryBlock().getStatements());
			if (tryReturn != null) {
				printer.println("Ok(_) => {");
				printer.indent();
				tryReturn.accept(this, arg);
				printer.println();
				printer.unindent();
				printer.println("}");
			} else {
				printer.println("Ok(_) => (),");
			}
			printer.unindent();
			printer.print("}");
		}

		if (n.getFinallyBlock().isPresent()) {
			printer.println();
			for (Statement stmt : n.getFinallyBlock().get().getStatements()) {
				stmt.accept(this, arg);
				printer.println();
			}
		}
	}

	/// Prints a try-with-resources declaration as `let name: Type = init`
	/// (name keyword-escaped; a `var` resource takes its initializer's
	/// resolved type).
	private void printResource(final VariableDeclarationExpr decl, final Object arg) {
		final VariableDeclarator v = decl.getVariables().get(0);
		printer.print("let ");
		printer.print(Java2Rust.escapeKeyword(v.getName().asString()));
		printer.print(": ");
		if (v.getType() instanceof VarType && v.getInitializer().isPresent()) {
			try {
				final ResolvedType ty = v.getInitializer().get().calculateResolvedType();
				if (ty.isReferenceType())
					printer.print(this.transpiler.typeMapper.typeName(ty.asReferenceType()));
			} catch (RuntimeException | StackOverflowError e) {
				transpiler.diagnostics.error(
					"Cannot resolve this resource's type: %s".formatted(Diagnostics.reason(e)), v);
			}
		} else {
			v.getType().accept(this, arg);
		}
		printer.print(" = ");
		v.getInitializer().ifPresent(i -> i.accept(this, arg));
	}

	/// A catch arm's filter, printed as the arm's guard (`Err(e) if <test> =>`) so a payload that fails the
	/// test falls to the next arm the way Java tries the next `catch`. The test is the assumed `java` crate's
	/// `instance_of::<T>(e)` free function — the same assumed declaration Java `instanceof` prints
	/// (visit(InstanceOfExpr)) — because a `match` cannot filter an arm by type: the `Err` payload has one type,
	/// so an unguarded arm swallows every exception. Two forms that LOOK like a filter and are not, measured
	/// with rustc: the `Err(e @ T)` printed before compiles past rustfmt but binds `T` as a second pattern
	/// (an `Err(_)` arm behind it is unreachable); an `Err(e) => if <test> {` arm compiles too, with the same
	/// unreachable warning, because the `if` is the arm's body, not a condition. One call per alternative of a
	/// multi-catch parameter's `UnionType` (`getElements()`), joined by `||`; the types print as in source syntax
	/// (D1), which is how a JDK type arrives bare.
	private void printCatchFilter(final Type t, final String name, final Object arg) {
		printer.print("if ");
		if (t instanceof UnionType union) {
			boolean first = true;
			for (final ReferenceType alternative : union.getElements()) {
				if (!first)
					printer.print(" || ");
				first = false;
				printer.print("java::lang::instance_of::<");
				alternative.accept(this, arg);
				printer.print(">(");
				printer.print(name);
				printer.print(")");
			}
			return;
		}
		printer.print("java::lang::instance_of::<");
		t.accept(this, arg);
		printer.print(">(");
		printer.print(name);
		printer.print(")");
	}

	/// Last `return` statement in a body, or null.
	private static ReturnStmt lastReturn(final List<Statement> stmts) {
		ReturnStmt r = null;
		for (Statement s : stmts)
			if (s instanceof ReturnStmt rs)
				r = rs;
		return r;
	}

	@Override
	public void visit(LocalClassDeclarationStmt n, Object arg) {
		// D-T12-1: member/local classes print as top-level structs (JavaPreanalyzer).
	}

	@Override
	public void visit(LocalRecordDeclarationStmt n, Object arg) {
		printer.startComment();
		printer.print("LocalRecordDeclarationStmt");
		printer.println(n.toString());
		printer.endComment();
	}

	@Override
	public void visit(final TypeParameter n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print(n.getName().asString());
		if (!isNullOrEmpty(n.getTypeBound())) {
			printer.print(" extends ");
			for (final Iterator<ClassOrInterfaceType> i = n.getTypeBound()
				.iterator(); i.hasNext(); ) {
				final ClassOrInterfaceType c = i.next();
				c.accept(this, arg);
				if (i.hasNext()) {
					printer.print(" & ");
				}
			}
		}
	}

	@Override
	public void visit(UnaryExpr n, Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printJavaComment(n.getComment().orElse(null), arg);
		// Rust has no ++/--. In statement position (a lone statement or a for-update) the value is
		// dropped, so a compound assignment is enough; where the value is read, the increment prints
		// as a block expression so the assignment and the yielded value are separate - a prefix one
		// yields the new value, a postfix one parks the old value in a temp named after its target.
		boolean embedded = isEmbeddedInStmt(n);
		boolean prefix = switch (n.getOperator()) {
			case PREFIX_INCREMENT, PREFIX_DECREMENT -> true;
			default -> false;
		};
		switch (n.getOperator()) {
		case PLUS:
			printer.print("+");
			break;
		case MINUS:
			printer.print("-");
			break;
		case BITWISE_COMPLEMENT:
			printer.print("!");
			break;
		case LOGICAL_COMPLEMENT:
			printer.print("!");
			break;
		case PREFIX_INCREMENT:
		case PREFIX_DECREMENT:
			if (embedded)
				printer.print("{ ");
			break;
		case POSTFIX_INCREMENT:
		case POSTFIX_DECREMENT:
			if (embedded)
				printer.print("{ let " + incrementTemp(n) + " = ");
			break;
		}

		n.getExpression().accept(this, arg);

		String step = switch (n.getOperator()) {
			case PREFIX_INCREMENT, POSTFIX_INCREMENT -> " += 1";
			case PREFIX_DECREMENT, POSTFIX_DECREMENT -> " -= 1";
			default -> "";
		};
		switch (n.getOperator()) {
		case PREFIX_INCREMENT:
		case PREFIX_DECREMENT:
		case POSTFIX_INCREMENT:
		case POSTFIX_DECREMENT:
			if (embedded) {
				if (prefix) {
					printer.print(step + "; ");
					n.getExpression().accept(this, arg);
					printer.print(" }");
				} else {
					printer.print("; ");
					n.getExpression().accept(this, arg);
					printer.print(step + "; " + incrementTemp(n) + " }");
				}
			} else
				printer.print(step);
			break;
		default:
		}
	}

	@Override
	public void visit(final UnknownType n, final Object arg) {
		printer.startComment();
		printer.print("UnknownType");
		printer.println(n.toString());
		printer.endComment();
	}

	@Override
	public void visit(final VariableDeclarationExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		n.getModifiers().accept(this, arg);
		printer.endComment();
		printer.print("");

		for (final Iterator<VariableDeclarator> i = n.getVariables().iterator(); i.hasNext(); ) {
			final VariableDeclarator v = i.next();
			v.accept(this, n.getCommonType());
			if (i.hasNext())
				printer.println(";");
		}
	}

	@Override
	public void visit(final VariableDeclarator n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);

		if (!this.isVarDeclStmt) {
			n.getName().accept(this, arg);
			return;
		}

		printer.print("let ");
		if (isMutating || isLocalMutated(n.getName()))
			printer.print("mut ");

		visit(n.getName(), arg);
		boolean isInitializedArray = n.getInitializer().isPresent() && (n.getInitializer()
			.get() instanceof ArrayInitializerExpr || n.getInitializer()
			.get() instanceof ArrayCreationExpr);
		// `var` declarations infer their type — no `: <type>` annotation.
		if (arg instanceof Type t && !(t instanceof VarType) && !isInitializedArray) {
			printer.print(": ");
			t.accept(this, arg);
		}
		if (n.getInitializer().isPresent()) {
			if (!isInitializedArray)
				printer.print(" = ");
			// The head (`: <ty> = `) of an array creation is this visit's own, only for a local:
			// a field, a static and an expression position already have the declaring site's text in front
			// of them. See {@link visit(ArrayCreationExpr)}.
			arrayDeclaration = isInitializedArray && n.getInitializer()
				.get() instanceof ArrayCreationExpr;
			n.getInitializer().get().accept(this, arg);
			arrayDeclaration = false;
		}
	}

	/// True if the local binding is mutated (assigned / ++ / --) anywhere in its
	/// enclosing block, so the `let` must be rendered `let mut`.
	boolean isLocalMutated(final SimpleName nameNode) {
		String name = nameNode.getIdentifier();
		Node scope = nameNode;
		while (scope != null && !(scope instanceof BlockStmt))
			scope = scope.getParentNode().orElse(null);
		if (scope == null)
			return false;
		return !scope.findAll(
			Node.class,
			node -> (node instanceof AssignExpr a && isNameExpr(
				a.getTarget(),
				name)) || (node instanceof UnaryExpr u && (u.getOperator() == UnaryExpr.Operator.PREFIX_INCREMENT || u.getOperator() == UnaryExpr.Operator.PREFIX_DECREMENT || u.getOperator() == UnaryExpr.Operator.POSTFIX_INCREMENT || u.getOperator() == UnaryExpr.Operator.POSTFIX_DECREMENT) && isNameExpr(
				u.getExpression(),
				name))).isEmpty();
	}

	@Override
	public void visit(final VoidType n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("void");
	}

	@Override
	public void visit(final WhileStmt n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("while ");
		n.getCondition().accept(this, arg);
		printer.print(" ");
		n.getBody().accept(this, arg);
	}

	@Override
	public void visit(final WildcardType n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("?");
		if (n.getExtendedType().isPresent()) {
			printer.print(" extends ");
			n.getExtendedType().get().accept(this, arg);
		}
		if (n.getSuperType().isPresent()) {
			printer.print(" super ");
			n.getSuperType().get().accept(this, arg);
		}
	}

	@Override
	public void visit(LambdaExpr n, Object arg) {
		//TODO: Push lambda (as RustLambda?) to stack, use it in param resolution
		printJavaComment(n.getComment().orElse(null), arg);

		List<Parameter> parameters = n.getParameters();

		printer.print("|");
		if (parameters != null) {
			for (Iterator<Parameter> i = parameters.iterator(); i.hasNext(); ) {
				Parameter p = i.next();
				p.accept(this, arg);
				if (i.hasNext()) {
					printer.print(", ");
				}
			}
		}
		printer.print("| ");

		Statement body = n.getBody();
		if (body instanceof ExpressionStmt stmt) {
			// Print the expression directly
			stmt.getExpression().accept(this, arg);
		} else {
			body.accept(this, arg);
		}
	}

	@Override
	public void visit(MethodReferenceExpr n, Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		Expression scope = n.getScope();
		String identifier = n.getIdentifier();
		if (scope != null) {
			n.getScope().accept(this, arg);
		}

		printer.print("::");
		if (n.getTypeArguments()
			//			.getTypeArguments()
			.isPresent()) {
			printer.print("<");
			for (Iterator<Type> i = n.getTypeArguments().get()
				//				.getTypeArguments()
				.iterator(); i.hasNext(); ) {
				Type p = i.next();
				p.accept(this, arg);
				if (i.hasNext()) {
					printer.print(", ");
				}
			}
			printer.print(">");
		}
		if (identifier != null) {
			printer.print(identifier);
		}

	}

	@Override
	public void visit(TypeExpr n, Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		if (n.getType() != null) {
			n.getType().accept(this, arg);
		}
	}

	@Override
	public void visit(UnparsableStmt n, Object arg) {
		printer.startComment();
		printer.print("UnparsableStmt");
		printer.println(n.toString());
		printer.endComment();
	}

	@Override
	public void visit(VarType n, Object arg) {
		// `var` inference: Rust infers the type, so emit nothing.
	}

	@Override
	public void visit(Modifier n, Object arg) {
		switch (n.getKeyword()) {
		case DEFAULT:
			printer.comment("default ");
			break;
		case PUBLIC:
			printer.endComment();
			printer.print("pub ");
			break;
		case PROTECTED:
			printer.comment("protected ");
			break;
		case PRIVATE:
			// everything is private by default in Rust
			break;
		case ABSTRACT:
			printer.comment("abstract ");
			break;
		case STATIC:
			printer.comment("static ");
			break;
		case FINAL:
			printer.comment("final ");
			break;
		case TRANSIENT:
			printer.comment("transient ");
			break;
		case VOLATILE:
			printer.comment("volatile ");
			break;
		case SYNCHRONIZED:
			printer.comment("synchronized ");
			break;
		case NATIVE:
			printer.comment("native ");
			break;
		case STRICTFP:
			printer.comment("strictfp ");
			break;
		case TRANSITIVE:
			printer.comment("transitive ");
			break;
		case SEALED:
			printer.comment("sealed ");
			break;
		case NON_SEALED:
			printer.comment("nonsealed ");
			break;
		}
	}

	@Override
	public void visit(SwitchExpr n, Object arg) {
		printer.print("match ");
		n.getSelector().accept(this, arg);
		printer.println(" {");
		n.getEntries().forEach(p -> p.accept(this, arg));
		printer.print("}");
	}

	@Override
	public void visit(TextBlockLiteralExpr n, Object arg) {
		printer.println("r#\"");
		List<String> lines = n.stripIndentOfLines().collect(Collectors.toList());
		lines.removeLast();
		lines.forEach(printer::println);
		printer.print("\"#");
	}

	@Override
	public void visit(YieldStmt n, Object arg) {
		// `yield` is a Rust keyword in nightly gen blocks.
		printer.print("yield ");
		n.getExpression().accept(this, arg);
	}

	@Override
	public void visit(TypePatternExpr n, Object arg) {
		printer.startComment();
		printer.print("TypePatternExpr");
		printer.println(n.toString());
		printer.endComment();
	}

	@Override
	public void visit(RecordPatternExpr n, Object arg) {
		printer.startComment();
		printer.print("RecordPatternExpr");
		printer.println(n.toString());
		printer.endComment();
	}

	@Override
	public void visit(MatchAllPatternExpr n, Object arg) {
		printer.startComment();
		printer.print("MatchAllPatternExpr");
		printer.println(n.toString());
		printer.endComment();
	}

	@Override
	public void visit(final MarkdownComment n, final Object arg) {
		printer.print("/**");
		printer.print(n.getContent());
		printer.println("*/");
	}

	boolean isEmbeddedInStmt(UnaryExpr n) {
		Node parent = n.getParentNode().get();
		return !(parent instanceof ExpressionStmt) && !(parent instanceof ForStmt);
	}

	/// The temp an embedded postfix increment parks the old value in: the target's own name plus
	/// `_` (`index1` -> `index1_`) so the block reads like the variable it came from; a target without
	/// a plain name (a call, another index) falls back to `value_`.
	private String incrementTemp(UnaryExpr n) {
		final Expression target = n.getExpression();
		String name = "value";
		if (target instanceof NameExpr ne)
			name = ne.getNameAsString();
		else if (target instanceof FieldAccessExpr fa)
			name = fa.getNameAsString();
		return Java2Rust.identifier(name) + "_";
	}

	private String toSnakeIfNecessary(String n) {
		String name = transpiler.registry.nameOf(n);
		if (name != null)
			return name;
		return Java2Rust.escapeKeyword(Java2Rust.identifier(n));
	}

	/// The name of the instance a member body reads `self` through. A constructor has no
	/// `self` - Rust has no binding for the value before it exists - so its body works on the
	/// local {@link ConstructorInfo.RECEIVER} that {@link ConstructorInfo.render} builds from
	/// a struct literal.
	private String receiver() {
		return this.method instanceof ConstructorInfo ? ConstructorInfo.RECEIVER : "self";
	}

	/// WS7: prints an enum constant as `<Enum>::<Variant>`; the enum name
	/// comes from the registered IR item when available.
	private void printEnumConstant(ResolvedValueDeclaration resolved) {
		try {
			String id = resolved.getType().asReferenceType().getId();
			RustItem item = transpiler.registry.item(id);
			if (item != null) {
				printer.print(item.name);
				printer.print("::");
			}
		} catch (RuntimeException | StackOverflowError t) {
			transpiler.diagnostics.error("Cannot find the enum this constant belongs to: %s".formatted(
				Diagnostics.reason(t)));
		}
		printer.print(Java2Rust.toPascalCase(resolved.getName()));
	}

	private void encapsulateIfNotBlock(Statement n, final Object arg) {
		if (n instanceof BlockStmt) {
			n.accept(this, arg);
		} else {
			printer.println("{");
			printer.indent();
			n.accept(this, arg);
			printer.unindent();
			printer.println();
			printer.print("}");
		}
	}

	/// How far up the composed superclass chain a field’s declaring class sits
	/// from the class being printed: 0 for its own field, n for n `base.` hops,
	/// -1 for a field of a class this one does not extend (printed bare).
	private int baseDepth(String declaringId) {
		try {
			if (Objects.equals(item.id(), declaringId))
				return 0;
			int depth = 1;
			for (RustItem sup : TypeInfo.supers(item.resolved.asClass(), transpiler)) {
				if (Objects.equals(sup.id(), declaringId))
					return depth;
				depth++;
			}
			return -1;
		} catch (RuntimeException | StackOverflowError t) {
			return -1;
		}
	}

	/// The Java id of the type a resolved member was declared in, the way {@link StaticInfo}
	/// keys a static field: its declaring type. Null for the declaration kinds that have none.
	private @Nullable String declaringType(ResolvedValueDeclaration value) {
		if (!value.isField())
			return null;
		return value.asField().declaringType().getId();
	}

	/// How a static field of a registered item is reached. D-CONST splits the two shapes:
	/// a promoted constant is declared inside the item's `impl` block, so its path carries
	/// the item's name (`crate::p::A::C`); a `static` global is declared beside the item —
	/// Rust has no static inside `impl` — so its path stops at the module (`crate::p::f`).
	/// The root follows D-PATH: `crate::` while the declaring crate is the one being printed,
	/// that crate's name otherwise. Falls back to {@link memberPath} (an enum constant, a
	/// member this run registered a name for but no static info behind) so the caller keeps
	/// whatever path that spelling gives.
	private @Nullable String staticFieldPath(String declaringId, String bare) {
		final @Nullable RustItem owner = transpiler.registry.item(declaringId);
		if (owner != null)
			for (StaticInfo field : owner.statics)
				if (field.name.equals(bare)) {
					// Asked, not read: `isConst` is only filled in by {@link StaticInfo.analyze},
					// and a reference printed before that leaves it false — the reference would then
					// point at the module while the same static's own declaration prints a `const`
					// inside the item. {@link StaticInfo.promotable} is the predicate that decides
					// the declaration and caches its answer, so both spellings agree.
					final boolean constant = field.promotable(transpiler);
					final boolean sameCrate = transpiler.registry.printing == null || owner.module.crate.name.equals(
						transpiler.registry.printing);
					final @Nullable String path = constant ? (sameCrate ? owner.path() : owner.absolutePath()) : (sameCrate ? owner.module.path.toString() : owner.module.absolute.toString());
					return "%s::%s".formatted(path, field.name);
				}
		return memberPath("%s.%s".formatted(declaringId, bare), bare);
	}

	/// Where a member that is not a value is reached: a nested type prints at its own module-level
	/// location (D-T12 flattens member classes and nested enums into the file's module, so the
	/// registered id `A.B.E` has no `crate::A::B` namespace in front of it) and an enum variant
	/// prints under the enum's bare D1 name in the PascalCase spelling this run declared it with
	/// (WS7). Unregistered ids — a JDK type in another crate — fall through to null so the caller
	/// keeps printing the scope chain.
	private @Nullable String memberTypePath(ResolvedValueDeclaration value, String bare) {
		if (value.isType())
			return transpiler.registry.nameOf(value.asType().getId());
		if (!value.isEnumConstant())
			return null;
		return variantPath(value.getType().asReferenceType().getId(), bare);
	}

	/// The same, for a scope that resolved as a type rather than a value: the
	/// {@link visit(FieldAccessExpr, Object)} catch arm reaches here when javaparser cannot resolve
	/// the whole chain, so only the scope's type id is known and the member id must be rebuilt as
	/// `<owner id>.<member>` — the way {@link JavaPreanalyzer} registers a nested type.
	private @Nullable String typeMemberPath(String ownerId, String bare) {
		final @Nullable String member = "%s.%s".formatted(ownerId, bare);
		if (transpiler.registry.item(member) != null)
			return transpiler.registry.nameOf(member);
		return variantPath(ownerId, bare);
	}

	/// The registered name of a member, when that name is a path: a member id (`<owner id>.<member>`) is
	/// registered under its declaring type’s path plus the member (see
	/// {@link JavaPreanalyzer#visit(VariableDeclarator, Object)}), so the path already names the scope —
	/// printing the scope as well splices the crate root into the middle of it. An id registered with
	/// the bare member name (D1 enums, instance fields) keeps printing `<scope>.<member>`.
	private @Nullable String memberPath(String id, String bare) {
		final @Nullable String found = transpiler.registry.nameOf(id);
		return found != null && !found.equals(bare) ? found : null;
	}

	/// How a constant of a registered enum is reached: `enum <Name> { PascalCase... }` declares the
	/// variants, so a reference spells the enum's registered name plus {@link TypeInfo}'s stored
	/// spelling — never the Java constant's raw `SCREAMING_CASE` name, which compiles against a
	/// variant that does not exist. Null when the owner has no such variant (then it was not an
	/// enum constant of a transpiled enum).
	private @Nullable String variantPath(String enumId, String bare) {
		final @Nullable RustItem owner = transpiler.registry.item(enumId);
		if (owner == null)
			return null;
		final String variant = Java2Rust.toPascalCase(bare);
		if (!owner.info.constants.contains(variant))
			return null;
		final @Nullable String path = transpiler.registry.nameOf(enumId);
		return "%s::%s".formatted(path == null ? owner.name : path, variant);
	}

	void printBodyUnwrapped(final Statement n, final Object arg) {
		if (n instanceof BlockStmt bs) {
			for (final Statement s : bs.getStatements()) {
				s.accept(this, arg);
				printer.println();
			}
		} else {
			n.accept(this, arg);
			printer.println();
		}
	}

	private void printOrphanCommentsBeforeThisChildNode(final Node node) {
		if (node instanceof Comment)
			return;

		if (node.getParentNode().isEmpty())
			return;
		Node parent = node.getParentNode().get();
		List<Node> everything = new LinkedList<Node>();
		everything.addAll(parent.getChildNodes());
		sortByBeginPosition(everything);
		int positionOfTheChild = -1;
		for (int i = 0; i < everything.size(); i++) {
			if (everything.get(i) == node)
				positionOfTheChild = i;
		}
		if (positionOfTheChild == -1)
			throw new RuntimeException("My index not found!!! " + node);
		int positionOfPreviousChild = -1;
		for (int i = positionOfTheChild - 1; i >= 0 && positionOfPreviousChild == -1; i--) {
			if (!(everything.get(i) instanceof Comment))
				positionOfPreviousChild = i;
		}
		for (int i = positionOfPreviousChild + 1; i < positionOfTheChild; i++) {
			Node nodeToPrint = everything.get(i);
			if (!(nodeToPrint instanceof Comment))
				throw new RuntimeException(
					"Expected comment, instead %s. Position of previous child: %d, position of child %d".formatted(
						nodeToPrint.getClass(),
						positionOfPreviousChild,
						positionOfTheChild));
			nodeToPrint.accept(this, null);
		}
	}

	private void printOrphanCommentsEnding(final Node node) {
		List<Node> everything = new LinkedList<Node>(node.getChildNodes());
		sortByBeginPosition(everything);
		if (everything.isEmpty()) {
			return;
		}

		int commentsAtEnd = 0;
		boolean findingComments = true;
		while (findingComments && commentsAtEnd < everything.size()) {
			Node last = everything.get(everything.size() - 1 - commentsAtEnd);
			findingComments = (last instanceof Comment);
			if (findingComments) {
				commentsAtEnd++;
			}
		}
		for (int i = 0; i < commentsAtEnd; i++) {
			everything.get(everything.size() - commentsAtEnd + i).accept(this, null);
		}
	}

	String acceptAndCut(Node n, final Object arg) {
		int mark = printer.push();
		n.accept(this, arg);
		String result = printer.getMark(mark);
		printer.pop();
		return result;
	}

	String defaultValue(String type) {
		return switch (type) {
			case "f64", "f32" -> "0.0";
			case "u64", "u32", "u16", "u8", "usize", "i64", "i32", "i16", "i8" -> "0";
			case "bool" -> "false";
			default -> "None";
		};
	}

	/// One bracket pair per Java dimension, `typeOrDefaultValue` at the leaf: `new int[2][3]`
	/// -> `[[0; 3]; 2]`. Used for both D4's declared type (with `_` sizes) and Java's default
	/// element value; the slice reference a slice site wants belongs to the printing site, not
	/// here ({@link sliceSite}).
	private String getArrayDeclaration(String typeOrDefaultValue, List<String> dims) {
		StringBuilder sb = new StringBuilder();
		sb.append(typeOrDefaultValue);
		reverse(dims);
		for (String s : dims) {
			sb.insert(0, "[");
			sb.append("; ").append(s).append("]");
		}
		reverse(dims);
		return sb.toString();
	}

	private void printJavaComment(final Comment javacomment, final Object arg) {
		if (javacomment != null) {
			javacomment.accept(this, arg);
		}
	}

	/// How an item prints as a static call receiver: its D-PATH type path (`crate::p::A`),
	/// the same description a resolved static call gets from
	/// {@link TypeMapper.describe} of `resolved.declaringType()`. Null when the owner has
	/// nothing registered to describe (an anonymous class with no id).
	private @Nullable String typeReceiver(@Nullable RustItem owner) {
		if (owner == null)
			return null;
		if (owner.resolved != null)
			return transpiler.typeMapper.describe(owner.resolved);
		return transpiler.registry.nameOf(owner.id());
	}

	/// Prints a non-type call scope (receiver) through its normal visitor
	/// path — simple names get snake_cased (`x_a_a`), `System.out`/`this.x`
	/// print unchanged. Type scopes (static calls) use printTypeScope instead.
	private void printScope(@Nullable Expression scope, final Object arg) {
		if (scope == null)
			return;
		scope.accept(this, arg);
	}

	/// D2: a type scope on a static call strips to the simple name
	/// (`java.util.List::of` → `List::of`). JavaParser parses dotted scopes
	/// as FieldAccessExprs, and `FieldAccessExpr.resolve()` does not solve
	/// package-qualified names, so the caller decides "this scope is a type"
	/// from the resolved call (static + explicit scope) instead.
	private void printTypeScope(@NotNull Expression scope, final Object arg) {
		String full = fullDottedName(scope);
		if (full != null)
			printer.print(full.substring(full.lastIndexOf('.') + 1));
		else
			scope.accept(this, arg);
	}

	/// The full dotted name of a NameExpr / nested-FieldAccessExpr
	/// expression (`java.util.List`), or null if the expression is some
	/// other shape.
	private @Nullable String fullDottedName(@NotNull Expression e) {
		if (e.isNameExpr())
			return e.asNameExpr().getNameAsString();
		if (e.isFieldAccessExpr()) {
			Expression sc = e.asFieldAccessExpr().getScope();
			if (sc == null)
				return e.asFieldAccessExpr().getNameAsString();
			String prefix = fullDottedName(sc);
			return prefix == null ? null : prefix + "." + e.asFieldAccessExpr().getNameAsString();
		}
		return null;
	}

	/// The methods this run registered that an unqualified call here could mean: every
	/// method named here with this many arguments, declared by the enclosing member’s type
	/// or one of its supertypes. javaparser’s own candidate list is walked in the JVM’s
	/// identity-hash order, so which entry of it a launch reaches is not a fact that
	/// survives two launches; this list is (see {@link propagates}, {@link report}).
	private List<FunctionInfo> candidates(final MethodCallExpr n) {
		final @Nullable RustItem owner = receiverItem(n);
		if (owner == null)
			return new ArrayList<>();
		return owner.candidates(n, transpiler);
	}

	/// Which item a call's receiver belongs to: the type the call sits in when it is written
	/// without a scope - or through `super`, whose chain already holds the composed supertypes
	/// ({@link RustData.enclosingItem}) - else the item the scope's own type was registered as
	/// ({@link NameRegistry.item}, keyed by qualified name; {@link RustItem}). A scope whose
	/// type this run never declared - a JDK or dependency type - has no item: nothing here
	/// can out-name that call, so javaparser's answer stands.
	private @Nullable RustItem receiverItem(final MethodCallExpr n) {
		final Expression scope = n.getScope().orElse(null);
		if (scope == null || scope instanceof SuperExpr)
			return RustData.enclosingItem(n);
		try {
			final @Nullable ResolvedType type = scope.calculateResolvedType();
			if (type != null && type.isReferenceType())
				return transpiler.registry.item(type.asReferenceType().getQualifiedName());
		} catch (RuntimeException | StackOverflowError _) {
			// The scope's type does not resolve either: nothing to out-name the call with.
			return null;
		}
		return null;
	}

	/// D-DET: which error an unqualified call propagates, decided without javaparser.
	/// javaparser’s most-applicable pass walks an overloaded call’s candidates in
	/// identity-hash order, so one call site resolves to a throwing overload in one launch and
	/// reports ambiguity in the next — and the printed `?` moves with the answer (measured
	/// 2026-11-05 on an unchanged tree: `ArrayUtils.removeElement` and `addFirst` print
	/// `remove(array, index)?` / `insert(0, array, element)?` in some launches and bare in
	/// others). The call propagates when every candidate propagates — the answer any
	/// plausible target gives; where they disagree, no `?`. Where nothing is registered to
	/// decide between (a receiver this run never declared), javaparser’s answer is kept.
	private @Nullable Set<ResolvedType> propagates(
		final MethodCallExpr n,
		final @Nullable Set<ResolvedType> javaparser
	) {
		final List<FunctionInfo> targets = candidates(n);
		if (targets.isEmpty())
			return javaparser;
		for (FunctionInfo target : targets)
			if (target.thrown().isEmpty())
				// A plausible target that propagates nothing: the call is not a sure `?`.
				return null;
		return targets.get(0).thrown();
	}

	/// D-T12-2: renders a single-abstract-method anonymous class as a
	/// closure; the SAM method's body statements become the closure body.
	private void printAnonClosure(ObjectCreationExpr n, Object arg) {
		MethodDeclaration m = n.getAnonymousClassBody()
			.get()
			.stream()
			.filter(x -> x instanceof MethodDeclaration md && !md.isStatic() && md.getBody()
				.isPresent())
			.map(x -> (MethodDeclaration) x)
			.findFirst()
			.orElse(null);
		String params = m == null ? "" : m.getParameters()
			.stream()
			.map(p -> toSnakeIfNecessary(p.getNameAsString()))
			.collect(Collectors.joining(", "));
		if (m == null || m.getBody().get().getStatements().isEmpty()) {
			printer.print("|");
			printer.print(params);
			printer.print("|");
			printer.print(" {}");
			return;
		}
		printer.print("|");
		printer.print(params);
		printer.println("| {");
		printer.indent();
		for (Statement s : m.getBody().get().getStatements()) {
			s.accept(this, arg);
			printer.println();
		}
		printer.unindent();
		printer.print("}");
	}

	private boolean stopHistorySearch(Node n) {
		return n instanceof VariableDeclarator || n instanceof MethodCallExpr || n instanceof Statement || n instanceof ArrayAccessExpr;
	}
}
