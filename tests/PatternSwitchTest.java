import org.junit.jupiter.api.Test;

public class PatternSwitchTest {

	@Test
	public void canConvertPatternSwitchToRust() {
		Java2Rust.assertConversion(
			"""
				public record Pair(int a, int b) {
				}
				public class A {
					String describe(Object o) {
						return switch (o) {
							case Pair(int x, int y) -> "pair " + x + y;
							case String s -> "str " + s;
							case Integer i -> "int " + i;
							default -> "other";
						};
					}
				}
				""", """
				use java::lang::*;

				#[derive(Debug, Hash, Eq, PartialEq)]
				pub struct Pair {
					a: i32,
					b: i32,
				}
				
				pub struct A;
				
				impl A {
					fn describe(&self, o: &Object) -> String {
						return match o {
						/* RecordPatternExprPair(int x, int y)
						*/  => "pair " + x + y,
						/* TypePatternExprString s
						*/  => "str " + s,
						/* TypePatternExprInteger i
						*/  => "int " + i,
						_ => "other",
						};
					}
				}
				""");
	}

	@Test
	public void canConvertGuardedPatternsToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					String describe(Object o) {
						return switch (o) {
							case Integer i when i > 0 -> "positive";
							case Integer i -> "non-positive";
							default -> "other";
						};
					}
				}
				""", """
				use java::lang::*;

				pub struct A;
				
				impl A {
					fn describe(&self, o: &Object) -> String {
						return match o {
						/* TypePatternExprInteger i
						*/  if i > 0 => "positive",
						/* TypePatternExprInteger i
						*/  => "non-positive",
						_ => "other",
						};
					}
				}
				""");
	}

	@Test
	public void canConvertInstanceofPatternToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					void m(Object o) {
						if (o instanceof String s) {
							System.out.println(s.length());
						}
						if (!(o instanceof Integer i)) {
							System.out.println("not int");
						}
					}
				}
				""", """
				use java::lang::*;

				pub struct A;
				
				impl A {
					fn m(&self, o: &Object) {
						if java::lang::instance_of::<String>(o) {
							System::out.println(&s.length());
						}
						if !(java::lang::instance_of::<Integer>(o)) {
							System::out.println("not int");
						}
					}
				}
				""");
	}

	@Test
	public void canConvertRecordPatternToRust() {
		Java2Rust.assertConversion(
			"""
				public record Pair(int a, int b) {
				}
				public class A {
					int sum(Object o) {
						if (o instanceof Pair(int x, int y)) {
							return x + y;
						}
						return 0;
					}
				}
				""", """
				use java::lang::*;

				#[derive(Debug, Hash, Eq, PartialEq)]
				pub struct Pair {
					a: i32,
					b: i32,
				}
				
				pub struct A;
				
				impl A {
					fn sum(&self, o: &Object) -> i32 {
						if java::lang::instance_of::<Pair>(o) {
							return x + y;
						}
						return 0;
					}
				}
				""");
	}

	@Test
	public void canPrintAnInstanceOfAsTheJavaCrateFunction() {
		Java2Rust.assertConversion(
			"""
				public class A {
					boolean m(Object o) {
						return o instanceof String;
					}
				}
				""", """
				use java::lang::*;

				pub struct A;
				
				impl A {
					fn m(&self, o: &Object) -> bool {
						return java::lang::instance_of::<String>(o);
					}
				}
				""");
	}

	@Test
	public void canPrintAnInstanceOfInsideACompoundCondition() {
		Java2Rust.assertConversion(
			"""
				public class A {
					boolean m(Object o, String s) {
						return o instanceof Integer && !(s instanceof Comparable);
					}
				}
				""", """
				use java::lang::*;

				pub struct A;
				
				impl A {
					fn m(&self, o: &Object, s: &String) -> bool {
						return java::lang::instance_of::<Integer>(o) && !(java::lang::instance_of::<Comparable>(s));
					}
				}
				""");
	}
}
