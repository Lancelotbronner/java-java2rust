package java2rust;

import com.github.javaparser.ast.*;
import com.github.javaparser.ast.body.*;
import com.github.javaparser.ast.comments.*;
import com.github.javaparser.ast.expr.*;
import com.github.javaparser.ast.modules.*;
import com.github.javaparser.ast.stmt.*;
import com.github.javaparser.ast.type.*;
import com.github.javaparser.ast.visitor.VoidVisitorAdapter;
import com.github.javaparser.resolution.UnsolvedSymbolException;
import com.github.javaparser.resolution.declarations.ResolvedMethodDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedValueDeclaration;
import com.github.javaparser.resolution.types.ResolvedType;
import com.github.javaparser.symbolsolver.javaparsermodel.declarations.JavaParserEnumConstantDeclaration;
import com.github.javaparser.symbolsolver.javaparsermodel.declarations.JavaParserFieldDeclaration;
import com.github.javaparser.symbolsolver.javaparsermodel.declarations.JavaParserParameterDeclaration;
import com.github.javaparser.quality.NotNull;
import com.github.javaparser.symbolsolver.javaparsermodel.declarations.JavaParserVariableDeclaration;
import com.github.javaparser.symbolsolver.reflectionmodel.ReflectionEnumConstantDeclaration;
import org.apache.commons.lang3.StringUtils;
import org.apache.commons.lang3.Strings;
import org.jspecify.annotations.Nullable;

import java.util.*;
import java.util.function.Function;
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
	private boolean isVarDeclStmt = true;
	private boolean isMutating = false;
	private boolean lastSwitchEntry = false;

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

	private void printJavadoc(final JavadocComment javadoc, final Object arg) {
		if (javadoc != null) {
			javadoc.accept(this, arg);
		}
	}

	String acceptAndCopy(Node n, final Object arg) {
		int mark = printer.push();
		n.accept(this, arg);
		String result = printer.getMark(mark);
		printer.drop();
		return result;
	}

	//	@Override
	//	public void visit(final EmptyTypeDeclaration n, final Object arg) {
	//		printJavaComment(n.getComment(), arg);
	//		printer.print(";");
	//
	//		printOrphanCommentsEnding(n);
	//	}

	@Override
	public void visit(AnnotationDeclaration n, Object arg) {
		printer.startComment();
		printer.print("AnnotationDeclaration");
		printer.println(n.toString());
		printer.endComment();
	}

	@Override
	public void visit(AnnotationMemberDeclaration n, Object arg) {
		printer.startComment();
		printer.print("AnnotationMemberDeclaration");
		printer.println(n.toString());
		printer.endComment();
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
		if (!isNullOrEmpty(n.getLevels())) {
			String type = acceptAndCut(n.getElementType(), arg);
			String typeOrDefaultValue = defaultValue(type);
			if (typeOrDefaultValue.equals("None"))
				type = "Option<" + type + ">";
			List<String> dims = n
				.getLevels()
				.stream()
				.map(e -> acceptAndCut(e, arg))
				.collect(Collectors.toList());

			printer.print(": ");
			printer.print(getArrayDeclaration(type, dims));

			printer.print(" = ");
			printer.print(getArrayDeclaration(typeOrDefaultValue, dims));

		} else {
			printer.print(" ");
			if (n.getInitializer().isPresent())
				n.getInitializer().get().accept(this, n.getElementType());
		}
	}

	@Override
	public void visit(final ArrayInitializerExpr n, final Object arg) {
		Type t = arg instanceof Type ? (Type) arg : null;
		printJavaComment(n.getComment().orElse(null), arg);

		if (!isNullOrEmpty(n.getValues())) {
			if (t != null) {
				// D4: the ArrayType renders every level as `[T; _]` — no size
				// is taken from the initializer.
				String type = acceptAndCut(t, arg);
				printer.print(": ");
				printer.print(type);
				printer.print(" = ");
			}
			printer.print("[");

			int mark = printer.push();
			for (Expression val : n.getValues()) {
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
		n.getValue().accept(this, arg);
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

	@Override
	public void visit(final BinaryExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		if (n.getOperator() == BinaryExpr.Operator.PLUS && isStringConcatenation(n)) {
			printStringExpression(n, arg);
			return;
		}
		n.getLeft().accept(this, arg);
		printer.print(" %s ".formatted(descriptionOf(n.getOperator())));
		n.getRight().accept(this, arg);
	}

	// Java `+` over a chain that includes a string literal has no Rust operator;
	// it becomes a single `format!` call (D10).
	private boolean isStringConcatenation(final BinaryExpr n) {
		return genStringExprSequence(n).stream()
			.anyMatch(node -> node instanceof StringLiteralExpr);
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
		n.getType().accept(this, arg);
		printer.print(".class");
	}

	@Override
	public void visit(final ClassOrInterfaceDeclaration n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);

		final boolean[] staticSearched = { true };
		Function<BodyDeclaration<?>, Boolean> selectFieldDeclarationBooleanFunction = mem -> {
			if (mem instanceof FieldDeclaration fd) {
				return fd.isStatic() == staticSearched[0];
			} else {
				return false;
			}
		};
		if (!isNullOrEmpty(n.getMembers()))
			printMembers(n.getMembers(), arg, selectFieldDeclarationBooleanFunction);

		if (!isNullOrEmpty(n.getImplementedTypes())) {
			printer.print("#[derive(");
			for (final Iterator<ClassOrInterfaceType> i = n
				.getImplementedTypes()
				.iterator(); i.hasNext(); ) {
				final ClassOrInterfaceType c = i.next();
				c.accept(this, arg);
				if (i.hasNext()) {
					printer.print(", ");
				}
			}
			printer.println(")]");
		}

		n.getModifiers().accept(this, arg);
		printer.endComment();

		if (n.isInterface()) {
			printer.print("trait ");
		} else {
			printer.print("struct ");
		}

		printer.print(n.getName().asString());

		printTypeParameters(n.getTypeParameters(), arg);

		if (!isNullOrEmpty(n.getExtendedTypes())) {
			if (n.isInterface()) {
				printer.print(" : ");

				boolean first = true;
				for (ClassOrInterfaceType i : n.getExtendedTypes()) {
					if (first)
						first = false;
					else
						printer.print(" + ");
					i.accept(this, arg);
				}
				printer.println(" {");
				printer.indent();
			} else {
				printer.println(" {");
				printer.indent();
				int count = n.getExtendedTypes().size() > 1 ? 0 : -1;
				for (final ClassOrInterfaceType c : n.getExtendedTypes()) {
					printer.print("base" + (count >= 0 ? ++count + "" : "") + ": ");
					c.accept(this, arg);
					printer.println(",");
				}
			}
		} else {
			printer.println(" {");
			printer.indent();
		}


		staticSearched[0] = false;
		if (!isNullOrEmpty(n.getMembers())) {
			printMembers(n.getMembers(), arg, selectFieldDeclarationBooleanFunction);
		}

		printOrphanCommentsEnding(n);

		if (!n.isInterface()) {
			printer.unindent();
			printer.println("}");
			printer.println("");

			printer.print("impl ");
			printer.print(n.getName().asString());

			printer.println(" {");
			printer.indent();
		}
		if (!isNullOrEmpty(n.getMembers())) {
			printMembers(n.getMembers(), arg, mem -> !(mem instanceof FieldDeclaration));
		}
		printer.unindent();
		printer.println("}");

	}

	private void printMembers(
		final List<BodyDeclaration<?>> members,
		final Object arg,
		Function<BodyDeclaration<?>, Boolean> filter
	) {
		for (final BodyDeclaration<?> member : members) {
			if (filter == null || filter.apply(member)) {
				member.accept(this, arg);
			}
		}
	}

	private void printTypeParameters(final List<TypeParameter> args, final Object arg) {
		if (!isNullOrEmpty(args)) {
			printer.print("<");
			for (final Iterator<TypeParameter> i = args.iterator(); i.hasNext(); ) {
				final TypeParameter t = i.next();
				t.accept(this, arg);
				if (i.hasNext()) {
					printer.print(", ");
				}
			}
			printer.print(">");
		}
	}

	@Override
	public void visit(final ClassOrInterfaceType n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);

		// D1: resolvable types print as their JDK alias or bare simple name,
		// with their type arguments rendered (Integer → i32, List → Vec, …).
		try {
			ResolvedType ty = n.resolve();
			if (ty != null && ty.isReferenceType()) {
				printer.print(this.transpiler.typeName(ty.asReferenceType()));
				if (!n.isUsingDiamondOperator()
					&& n.getTypeArguments().isPresent()
					&& !n.getTypeArguments().get().isEmpty())
					printTypeArgs(n.getTypeArguments().get(), arg);
				return;
			}
		} catch (Throwable e) {
			System.err.printf("In ClassOrInterfaceType: %s\n", e.getLocalizedMessage());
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
				printTypeArgs(n.getTypeArguments().get(), arg);
		}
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
			return prefix == null
				? null
				: prefix + "." + e.asFieldAccessExpr().getNameAsString();
		}
		return null;
	}

	@Override
	public void visit(final CompilationUnit n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);

		if (n.getPackageDeclaration().isPresent()) {
			n.getPackageDeclaration().get().accept(this, arg);
		}

        /*
        if (!isNullOrEmpty(n.getImports())) {
            for (final ImportDeclaration i : n.getImports()) {
                i.accept(this, arg);
            }
            printer.printLn();
        }
        */

		if (!isNullOrEmpty(n.getTypes())) {
			for (final Iterator<TypeDeclaration<?>> i = n.getTypes().iterator(); i.hasNext(); ) {
				i.next().accept(this, arg);
				printer.println();
				if (i.hasNext()) {
					printer.println();
				}
			}
		}

		printOrphanCommentsEnding(n);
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
			if (op == UnaryExpr.Operator.POSTFIX_INCREMENT
				|| op == UnaryExpr.Operator.PREFIX_INCREMENT
				|| op == UnaryExpr.Operator.POSTFIX_DECREMENT
				|| op == UnaryExpr.Operator.PREFIX_DECREMENT) {
				printer.print("let v = ");
				ue.getExpression().accept(this, arg);
				printer.print("; ");
				ue.getExpression().accept(this, arg);
				printer.print(op == UnaryExpr.Operator.POSTFIX_INCREMENT
					|| op == UnaryExpr.Operator.PREFIX_INCREMENT ? " += 1; v" : " -= 1; v");
				return;
			}
		}
		e.accept(this, arg);
	}

	@Override
	public void visit(final ConstructorDeclaration n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		n.getModifiers().accept(this, arg);
		printer.endComment();

		printTypeParameters(n.getTypeParameters(), arg);
		if (!n.getTypeParameters().isEmpty()) {
			printer.print(" ");
		}
		printer.print("fn new");

		printer.print("(");
		if (!n.getParameters().isEmpty()) {
			for (final Iterator<Parameter> i = n.getParameters().iterator(); i.hasNext(); ) {
				final Parameter p = i.next();
				p.accept(this, arg);
				if (i.hasNext()) {
					printer.print(", ");
				}
			}
		}
		printer.print(") -> ");
		printer.print(n.getName().asString());

		if (!isNullOrEmpty(n.getThrownExceptions())) {
			printer.print(" throws ");
			for (final Iterator<ReferenceType> i = n
				.getThrownExceptions()
				.iterator(); i.hasNext(); ) {
				final ReferenceType referenceType = i.next();
				referenceType.accept(this, arg);
				if (i.hasNext()) {
					printer.print(", ");
				}
			}
		}
		printer.print(" ");
		n.getBody().accept(this, arg);
		printer.println("\n");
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
	public void visit(final EnumConstantDeclaration n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print(Java2Rust.toPascalCase(n.getName().asString()));

		if (n.getArguments() != null) {
			printArguments(n.getArguments(), arg);
		}

		if (!n.getClassBody().isEmpty()) {
			printer.println(" {");
			printer.indent();
			printMembers(n.getClassBody(), arg, null);
			printer.unindent();
			printer.println("}");
		}
	}

	@Override
	public void visit(final EnumDeclaration n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		n.getModifiers().accept(this, arg);
		printer.endComment();

		printer.print("enum ");
		printer.print(n.getName().asString());

		if (!n.getImplementedTypes().isEmpty()) {
			printer.print(" implements ");
			for (final Iterator<ClassOrInterfaceType> i = n
				.getImplementedTypes()
				.iterator(); i.hasNext(); ) {
				final ClassOrInterfaceType c = i.next();
				c.accept(this, arg);
				if (i.hasNext()) {
					printer.print(", ");
				}
			}
		}

		printer.println(" {");
		printer.indent();
		if (n.getEntries() != null) {
			for (final Iterator<EnumConstantDeclaration> i = n
				.getEntries()
				.iterator(); i.hasNext(); ) {
				final EnumConstantDeclaration e = i.next();
				e.accept(this, arg);
				if (i.hasNext()) {
					printer.print(", ");
				}
			}
		}
		if (!n.getMembers().isEmpty()) {
			printer.println(";");
			printMembers(n.getMembers(), arg, null);
		} else {
			if (!n.getEntries().isEmpty()) {
				printer.println();
			}
		}
		printer.unindent();
		printer.print("}");
	}

	@Override
	public void visit(final ExplicitConstructorInvocationStmt n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		if (n.isThis()) {
			if (n.getTypeArguments().isPresent())
				printTypeArgs(n.getTypeArguments().get(), arg);
			printer.print("this");
		} else {
			if (n.getExpression().isPresent()) {
				n.getExpression().get().accept(this, arg);
				printer.print(".");
			}
			if (n.getTypeArguments().isPresent())
				printTypeArgs(n.getTypeArguments().get(), arg);
			printer.print("super");
		}
		printArguments(n.getArguments(), arg);
		printer.print(";");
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
		n.getScope().accept(this, arg);

		String access = ".";
		String name = n.getNameAsString();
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

			ResolvedType ty = value.getType();
			if (ty.isReferenceType()) {
				String id = "%s.%s".formatted(ty.asReferenceType().getId(), n.getNameAsString());
				name = transpiler.nameOf(id, name);
			}
		} catch (UnsolvedSymbolException _) {
			// Assume it's a local type instead
			try {
				ResolvedType scope = n.getScope().calculateResolvedType();
				access = "::";
				name = transpiler.nameOf(scope.describe() + "." + name, name);
			} catch (Throwable e) {
				if (e.getLocalizedMessage() != null)
					System.err.printf("In unsolved FieldAccessExpr: %s\n", e.getLocalizedMessage());
				else
					System.err.printf("In unsolved FieldAccessExpr: %s\n", e);
			}
		} catch (Throwable e) {
			if (e.getLocalizedMessage() != null)
				System.err.printf("In FieldAccessExpr: %s\n", e.getLocalizedMessage());
			else
				System.err.printf("In FieldAccessExpr: %s\n", e);
		}

		printer.print(access + name);
	}

	@Override
	public void visit(final FieldDeclaration n, final Object arg) {
		printOrphanCommentsBeforeThisChildNode(n);

		printJavaComment(n.getComment().orElse(null), arg);
		n.getModifiers().accept(this, arg);
		printer.endComment();

		// indent if necessary
		printer.print("");

		for (final Iterator<VariableDeclarator> i = n.getVariables().iterator(); i.hasNext(); ) {
			final VariableDeclarator var = i.next();

			var.accept(this, n.getCommonType());
			if (i.hasNext()) {
				printer.print(", ");
			}
		}

		printer.println(",");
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
		return e instanceof UnaryExpr ue && (ue.getOperator() == UnaryExpr.Operator.POSTFIX_INCREMENT || ue.getOperator() == UnaryExpr.Operator.PREFIX_INCREMENT) && isNameExpr(ue.getExpression(),
			varName);
	}

	boolean isDecrementOf(final Expression e, final String varName) {
		return e instanceof UnaryExpr ue && (ue.getOperator() == UnaryExpr.Operator.POSTFIX_DECREMENT || ue.getOperator() == UnaryExpr.Operator.PREFIX_DECREMENT) && isNameExpr(ue.getExpression(),
			varName);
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
		return !scope
			.findAll(Node.class, node -> (node instanceof AssignExpr a && isNameExpr(a.getTarget(), name))
				|| (node instanceof UnaryExpr u && (u.getOperator() == UnaryExpr.Operator.PREFIX_INCREMENT || u.getOperator() == UnaryExpr.Operator.PREFIX_DECREMENT || u.getOperator() == UnaryExpr.Operator.POSTFIX_INCREMENT || u.getOperator() == UnaryExpr.Operator.POSTFIX_DECREMENT)
					&& isNameExpr(u.getExpression(), name)))
			.isEmpty();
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
	public void visit(final InitializerDeclaration n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		if (n.isStatic()) {
			printer.print("static ");
		}
		n.getBody().accept(this, arg);
	}

	@Override
	public void visit(final InstanceOfExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		n.getExpression().accept(this, arg);
		printer.print(" instanceof ");
		n.getType().accept(this, arg);
	}

	@Override
	public void visit(final IntegerLiteralExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		String output = removePlusAndSuffix(n.getValue());
		if (isFloatInHistory(n)) {
			printer.print(output + ".0");

		} else {
			printer.print(output);
		}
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
	public void visit(MarkerAnnotationExpr n, Object arg) {
		// Annotations without a Rust attribute counterpart are dropped silently
		// (WS8) — a debug comment here corrupted the following declaration.
	}

	@Override
	public void visit(final MemberValuePair n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print(n.getName().asString());
		printer.print(" = ");
		n.getValue().accept(this, arg);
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
			name = this.transpiler.nameOf(resolved.getQualifiedSignature(), name);
			isVoid = resolved.getReturnType().isVoid();

			FunctionInfo method = this.transpiler.method(resolved);
			if (method != null && !method.thrown().isEmpty())
				thrown = method.thrown();
			if (method != null)
				isMutating = method.params().isMutSelf();

			if (n.getScope().isEmpty())
				scope = resolved.isStatic() ? transpiler.describe(resolved.declaringType()) : "self";
		} catch (Throwable e) {
			System.err.printf("In MethodCallExpr: %s\n", e.getLocalizedMessage());
			// Unresolved call: fall back to the raw name through the same
			// snake_case/keyword path as resolved names.
			name = toSnakeIfNecessary(name);
		}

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
	public void visit(final MethodDeclaration n, final Object arg) {
		printOrphanCommentsBeforeThisChildNode(n);

		printJavaComment(n.getComment().orElse(null), arg);

		for (AnnotationExpr a : n.getAnnotations()) {
			if (a.getName().getIdentifier().equals("Test")) {
				printer.println("#[test]");
			}
		}
		n.getModifiers().accept(this, arg);
		printer.endComment();
		printer.print("fn ");
		if (n.isDefault()) {
			printer.print("default ");
		}
		printTypeParameters(n.getTypeParameters(), arg);
		if (!isNullOrEmpty(n.getTypeParameters())) {
			printer.print(" ");
		}

		int mark = printer.push();
		n.getType().accept(this, arg);
		String typeString = printer.getMark(mark);
		printer.pop();
		printer.print(toSnakeIfNecessary(n.getName().asString()));

		printer.print("(");
		if (!n.isStatic()) {
			printer.print("&self");
			if (!isNullOrEmpty(n.getParameters()))
				printer.print(", ");
		}
		if (!isNullOrEmpty(n.getParameters())) {
			for (final Iterator<Parameter> i = n.getParameters().iterator(); i.hasNext(); ) {
				final Parameter p = i.next();
				p.accept(this, arg);
				if (i.hasNext()) {
					printer.print(", ");
				}
			}
		}
		printer.print(") ");
		if (!typeString.equals("void")) {
			printer.print("-> ");

			//				if (n.getArrayCount() > 0) {
			//					printer.print("/* ");
			//					for (int i = 0; i < n.getArrayCount(); i++) {
			//						printer.print("[]");
			//					}
			//					printer.print(" */");
			//				}

			if (!isNullOrEmpty(n.getThrownExceptions())) {
				replaceThrows(n, arg, typeString);
			} else {
				printer.print(typeString);
			}
			printer.print(" ");
		} else {
			if (!isNullOrEmpty(n.getThrownExceptions())) {
				printer.print(" -> ");
				replaceThrows(n, arg, "Void");
			}
		}
		if (n.getBody().isEmpty()) {
			printer.print(";");
		} else {
			n.getBody().get().accept(this, arg);
		}
		printer.println("\n");
	}

	@Override
	public void visit(final NameExpr n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		String name = toSnakeIfNecessary(n.getNameAsString());
		boolean error = false;

		try {
			ResolvedValueDeclaration resolved = n.resolve();
			if (resolved.isField() && item != null) {
				// D-T12-1: a field of another (flattened) class prints bare;
				// the enclosing class's own field prints as `self.`.
				if (Objects.equals(item.id(), resolved.asField().declaringType().getId()))
					printer.print("self.");
				printer.print(name);
			} else if (resolved instanceof JavaParserEnumConstantDeclaration || resolved instanceof ReflectionEnumConstantDeclaration) {
				// WS7: enum constants print as `<Enum>::<Variant>` (Color::Red).
				printEnumConstant(resolved);
			} else if (resolved instanceof JavaParserParameterDeclaration java) {
				RustParam param = this.method.params().java(java.getWrappedNode());
				if (param != null) {
					if (this.isMutating)
						param.isMutable = true;
					printer.print(param.name);
				} else {
					Node parent = java.getWrappedNode().getParentNode().orElse(null);
					if (parent instanceof LambdaExpr) {} else {
						//TODO: This may happen in sub-method declarations such as anonymous classes, use a method stack instead.
						//TODO: This may happen in catch clauses
						System.err.printf(
							"In NameExpr: could not match parameter '%s' to method.\n\t method: %s\n",
							java.getWrappedNode(),
							this.method);
					}
					printer.print(name);
				}
			} else if (resolved instanceof JavaParserVariableDeclaration || resolved instanceof JavaParserFieldDeclaration) {
				//TODO: Get their values and add later
				printer.print(name);
			} else {
				System.err.printf("In NameExpr: unknown resolved value: %s\n", resolved.getType());
				error = true;
			}
		} catch (UnsolvedSymbolException e) {
			//TODO: Check that this name actually resolves to a type first
			printer.print(name);
		} catch (Throwable t) {
			if (t.getLocalizedMessage() != null)
				System.err.printf("In NameExpr: %s\n", t.getLocalizedMessage());
			else
				System.err.printf("In NameExpr: %s\n", t);
			error = true;
		}

		if (error)
			printer.print(name);

		/*
		Optional<Pair<TypeDescription, Node>> b = idTracker.findDeclarationNodeFor(
			n.getName()
				.asString(), n);

		if (b.isPresent() && (NodeEvaluator.isNonStaticFieldDeclaration(b.get().b) && idTracker.isOutsideConstructor() || NodeEvaluator.isNonStaticMethodDeclaration(
			b.get().b))) {
			printer.print("self.");
		}
		*/

		printOrphanCommentsEnding(n);
	}

	/// WS7: prints an enum constant as `<Enum>::<Variant>`; the enum name
	/// comes from the registered IR item when available.
	private void printEnumConstant(ResolvedValueDeclaration resolved) {
		try {
			String id = resolved.getType().asReferenceType().getId();
			RustItem item = transpiler.item(id);
			if (item != null) {
				printer.print(item.name);
				printer.print("::");
			}
		} catch (Throwable t) {
			System.err.printf("In printEnumConstant: %s\n", t.getLocalizedMessage());
		}
		printer.print(Java2Rust.toPascalCase(resolved.getName()));
	}

	/// True when the expression is a bare name resolving to an enum constant.
	private static boolean isEnumConstant(@Nullable Expression e) {
		if (e == null || !e.isNameExpr())
			return false;
		try {
			return e.asNameExpr().resolve().isEnumConstant();
		} catch (Throwable t) {
			return false;
		}
	}

	@Override
	public void visit(NormalAnnotationExpr n, Object arg) {
		// Annotations without a Rust attribute counterpart are dropped silently (WS8).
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
		if (n.getAnonymousClassBody().isPresent() && JavaTranspiler.isSam(n.getType())) {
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
			// D-T12-2: the body is a top-level `struct Anon` (DeclVisitor).
			printer.print(transpiler.anonClasses.getOrDefault(n, "Anon"));
		} else {
			n.getType().accept(this, arg);
		}
		printer.print("::new");

		printArguments(n.getArguments(), arg);
	}

	/// D-T12-2: renders a single-abstract-method anonymous class as a
	/// closure; the SAM method's body statements become the closure body.
	private void printAnonClosure(ObjectCreationExpr n, Object arg) {
		MethodDeclaration m = n.getAnonymousClassBody().get().stream()
			.filter(x -> x instanceof MethodDeclaration md && !md.isStatic() && md.getBody().isPresent())
			.map(x -> (MethodDeclaration) x)
			.findFirst()
			.orElse(null);
		String params = m == null
			? ""
			: m.getParameters().stream()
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

	@Override
	public void visit(final PackageDeclaration n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("// package ");
		n.getName().accept(this, arg);
		printer.println(";");
		printer.println();

		printOrphanCommentsEnding(n);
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
				final boolean hasPatterns = se.getEntries().stream()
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
				n.getExpression().get().accept(this, arg);
				//				if (idTracker.hasThrows()) {
				//					printer.print(")");
				//				}
			}
		}
		if (!enumReturn)
			printer.print(";");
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

	@Override
	public void visit(SingleMemberAnnotationExpr n, Object arg) {
		// Annotations without a Rust attribute counterpart are dropped silently (WS8).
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
		if (n.getTypeName().isPresent()) {
			n.getTypeName().get().accept(this, arg);
			printer.print(".");
		}
		printer.print("super");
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
		final List<Statement> stmts = (n.getStatements().size() == 1
			&& n.getStatements().get(0) instanceof BlockStmt b)
				? b.getStatements()
				: n.getStatements();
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
			printer.print("self");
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
				printer.print("Err(e @ ");
				c.getParameter().getType().accept(this, arg);
				printer.print(") => ");
				c.getBody().accept(this, arg);
				printer.println(",");
			}
			// WS4: the catch-all swallows (no `Err(e)?` rethrow arm). A Java
			// `return` in the last catch clause / try body is re-emitted in the
			// `Err(_)` / `Ok(_)` arms so every arm diverges
			// (canConvertMultiCatchOrSyntaxToRust).
			final ReturnStmt catchReturn = n.getCatchClauses().isEmpty()
				? null
				: lastReturn(n.getCatchClauses().get(n.getCatchClauses().size() - 1).getBody().getStatements());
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
					printer.print(this.transpiler.typeName(ty.asReferenceType()));
			} catch (Throwable e) {
				System.err.printf("In printResource: %s\n", e.getLocalizedMessage());
			}
		} else {
			v.getType().accept(this, arg);
		}
		printer.print(" = ");
		v.getInitializer().ifPresent(i -> i.accept(this, arg));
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
		// D-T12-1: member/local classes print as top-level structs (DeclVisitor).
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
			for (final Iterator<ClassOrInterfaceType> i = n
				.getTypeBound()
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
		case POSTFIX_INCREMENT:
		case POSTFIX_DECREMENT:
			break;
		}

		n.getExpression().accept(this, arg);

		switch (n.getOperator()) {
		case PREFIX_INCREMENT:
		case POSTFIX_INCREMENT:
			printer.print(" += 1");
			if (isEmbeddedInStmt(n))
				printer.print(" /* check: UnaryExpr */");
			break;
		case PREFIX_DECREMENT:
		case POSTFIX_DECREMENT:
			printer.print(" -= 1");
			if (isEmbeddedInStmt(n))
				printer.print("/* check: UnaryExpr */");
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
		boolean isInitializedArray = n.getInitializer().isPresent() && (n
			.getInitializer()
			.get() instanceof ArrayInitializerExpr || n
			.getInitializer()
			.get() instanceof ArrayCreationExpr);
		// `var` declarations infer their type — no `: <type>` annotation.
		if (arg instanceof Type t && !(t instanceof VarType) && !isInitializedArray) {
			printer.print(": ");
			t.accept(this, arg);
		}
		if (n.getInitializer().isPresent()) {
			if (!isInitializedArray)
				printer.print(" = ");
			n.getInitializer().get().accept(this, arg);
		}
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
	public void visit(final ImportDeclaration n, final Object arg) {
		printJavaComment(n.getComment().orElse(null), arg);
		printer.print("use ");
		if (n.isStatic()) {
			printer.comment("static");
		}
		n.getName().accept(this, arg);
		if (n.isAsterisk()) {
			printer.print("::*");
		}
		printer.println(";");

		printOrphanCommentsEnding(n);
	}

	@Override
	public void visit(ModuleDeclaration n, Object arg) {
		printer.startComment();
		printer.print("ModuleDeclaration");
		printer.println(n.toString());
		printer.endComment();
	}

	@Override
	public void visit(ModuleRequiresDirective n, Object arg) {
		printer.startComment();
		printer.print("ModuleRequiresDirective");
		printer.println(n.toString());
		printer.endComment();
	}

	@Override
	public void visit(ModuleExportsDirective n, Object arg) {
		printer.startComment();
		printer.print("ModuleExportsDirective");
		printer.println(n.toString());
		printer.endComment();
	}

	@Override
	public void visit(ModuleProvidesDirective n, Object arg) {
		printer.startComment();
		printer.print("ModuleProvidesDirective");
		printer.println(n.toString());
		printer.endComment();
	}

	@Override
	public void visit(ModuleUsesDirective n, Object arg) {
		printer.startComment();
		printer.print("ModuleUsesDirective");
		printer.println(n.toString());
		printer.endComment();
	}

	@Override
	public void visit(ModuleOpensDirective n, Object arg) {
		printer.startComment();
		printer.print("ModuleOpensDirective");
		printer.println(n.toString());
		printer.endComment();
	}

	@Override
	public void visit(UnparsableStmt n, Object arg) {
		printer.startComment();
		printer.print("UnparsableStmt");
		printer.println(n.toString());
		printer.endComment();
	}

	@Override
	public void visit(ReceiverParameter n, Object arg) {
		printer.startComment();
		printer.print("ReceiverParameter");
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
	public void visit(RecordDeclaration n, Object arg) {
		printer.startComment();
		printer.print("RecordDeclaration");
		printer.println(n.toString());
		printer.endComment();
	}

	@Override
	public void visit(CompactConstructorDeclaration n, Object arg) {
		printer.startComment();
		printer.print("CompactConstructorDeclaration");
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

	private String toSnakeIfNecessary(String n) {
		String name = transpiler.nameOf(n);
		if (name != null)
			return name;
		return Java2Rust.escapeKeyword(Java2Rust.identifier(n));
	}

	private void replaceThrows(MethodDeclaration n, Object arg, String typeString) {
		printer.startComment();
		printer.comment("throws ");
		for (final Iterator<ReferenceType> i = n.getThrownExceptions().iterator(); i.hasNext(); ) {
			final ReferenceType name = i.next();
			name.accept(this, arg);
			if (i.hasNext()) {
				printer.comment(", ");
			}
		}
		printer.endComment();
		printer.print("Result<");
		printer.print(typeString);
		printer.print(", Rc<Exception>>");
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

	private void printArguments(final List<Expression> args, final Object arg) {
		printer.print("(");
		if (!isNullOrEmpty(args)) {
			for (final Iterator<Expression> i = args.iterator(); i.hasNext(); ) {
				final Expression e = i.next();
				if (e instanceof NameExpr ne) {
					/*
					Optional<Pair<TypeDescription, Node>> decl = idTracker.findDeclarationNodeFor(
						ne.getName()
							.asString(), ne);
					if (decl.isPresent() && decl.get().b != null) {
						final TypeDescription left = decl.get().a;
						if (left != null && (!left.clazz.isPrimitive() || left.getArrayCount() > 0)) {
							printer.print("&");
						}
					}
					 */
				} else if (e instanceof MethodCallExpr) {
					printer.print("&");
				}
				e.accept(this, arg);
				if (i.hasNext()) {
					printer.print(", ");
				}
			}
		}
		printer.print(")");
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

	String replaceLengthAtEnd(String fieldAccess) {
		if (fieldAccess.equals("length"))
			return "len()";
		else
			return fieldAccess;
	}

	List<Node> genStringExprSequence(BinaryExpr n) {
		List<Node> result = new ArrayList<>();
		if (n.getOperator() == BinaryExpr.Operator.PLUS) {
			genStringPart(n.getLeft(), result);
			genStringPart(n.getRight(), result);
		} else {
			result.add(n);
			return result;
		}


		return result;
	}

	private void genStringPart(Node n, List<Node> result) {
		if (n instanceof BinaryExpr) {
			result.addAll(genStringExprSequence(((BinaryExpr) n)));
		} else {
			result.add(n);
		}
	}

	// Emits `format!("…")` for a `+` chain: string literals stay inline in the
	// format string, variable operands become named inline arguments `{ident}`
	// (complex expressions get a generated name, `{a0 = …}`) — D10.
	private void printStringExpression(BinaryExpr n, final Object arg) {
		List<Node> binChain = genStringExprSequence(n);
		printer.print("format!(\"");
		int nameIndex = 0;
		for (Node node : binChain) {
			if (node instanceof StringLiteralExpr) {
				printer.print(((StringLiteralExpr) node).getValue());
			} else {
				String rendered = acceptAndCut(node, arg);
				if (rendered.matches("[a-z_][a-z0-9_]*")) {
					printer.print("{" + rendered + "}");
				} else {
					printer.print("{a" + nameIndex++ + " = " + rendered + "}");
				}
			}
		}
		printer.print("\")");
	}

	boolean isFloatInSiblings(Node n) {
		if (n == null || n.getParentNode().isEmpty())
			return false;
		if (stopHistorySearch(n.getParentNode().get()))
			return false;
		List<Node> siblings = n.getParentNode().get().getChildNodes();
		for (Node sibling : siblings) {
			//			if (idTracker.isFloat(sibling)) {
			//				return true;
			//			}
		}
		return false;
	}

	/*
	@Override
	public void visit(final IntegerLiteralMinValueExpr n, final Object arg) {
		printJavaComment(n.getComment(), arg);
		printer.print(n.getValue());
	}

	@Override
	public void visit(final LongLiteralMinValueExpr n, final Object arg) {
		printJavaComment(n.getComment(), arg);
		printer.print(n.getValue());
	}

	@Override
	public void visit(MultiTypeParameter n, Object arg) {
		printModifiers(n.getModifiers());

		Type type = n.getType();
		if (type != null) {
			type.accept(this, arg);
		}

		printer.print(" ");
		n
			.getId()
			.accept(this, arg);
	}

	@Override
	public void visit(final TypeDeclarationStmt n, final Object arg) {
		printJavaComment(n.getComment(), arg);
		n
			.getTypeDeclaration()
			.accept(this, arg);
	}
	 */

	boolean isFloatInHistory(Node n) {
		if (stopHistorySearch(n))
			return false;
		if (n == null)
			return false;
		if (isFloatInSiblings(n))
			return true;
		//		Class clazz = idTracker.getType(n);
		//		if (idTracker.isFloat(clazz)) {
		//			return true;
		//		} else {
		return isFloatInHistory(n.getParentNode().orElse(null));
		//		}
	}

	/*
	@Override
	public void visit(final EmptyMemberDeclaration n, final Object arg) {
		printJavaComment(n.getComment(), arg);
		printer.print(";");
	}
	 */

	private boolean stopHistorySearch(Node n) {
		return n instanceof VariableDeclarator || n instanceof MethodCallExpr || n instanceof Statement || n instanceof ArrayAccessExpr;
	}
}
