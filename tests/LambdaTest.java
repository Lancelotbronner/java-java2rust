import org.junit.jupiter.api.Test;

public class LambdaTest {

	@Test
	public void canConvertLambdaToRust() {
		String java = """
			class A {
				void process() {
					Runnable r = () -> System.out.println("hello");
				}
			}
			""";
		// D1: resolvable types print as bare simple names (java::lang::Runnable → Runnable)
		String expected = """
		use java::lang::*;

		struct A;

		impl A {
			fn process(&self) {
				let r: Runnable = || System::out.println("hello");
			}
		}
		""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertLambdaWithParamsToRust() {
		String java = """
			class A {
				void process() {
					java.util.function.Function<Integer, Integer> f = x -> x * 2;
				}
			}
			""";
		// D1: resolvable types print as bare simple names; wrappers unbox (Integer → i32)
		String expected = """
		struct A;

		impl A {
			fn process(&self) {
				let f: java::util::function::Function = |x| x * 2;
			}
		}
		""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertLambdaClosureToRust() {
		String java = """
			class A {
				void process() {
					Runnable r = () -> System.out.println("hello");
				}
			}
			""";
		String expected = """
		use java::lang::*;

		struct A;

		impl A {
			fn process(&self) {
				let r: Runnable = || System::out.println("hello");
			}
		}
		""";
		Java2Rust.assertConversion(java, expected);
	}

	@Test
	public void canConvertFunctionalInterfacesToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					@FunctionalInterface
					interface Converter {
						String convert(int x);
					}
					java.util.function.Supplier<String> s = () -> "x";
					java.util.function.Consumer<Integer> c = v -> System.out.println(v);
					java.util.function.Predicate<String> p = x -> x.isEmpty();
					java.util.function.BiFunction<String, Integer, String> b = (x, y) -> x + y;
					Converter conv = x -> "n" + x;
				}
				""", """
				use java::lang::*;

				pub struct A {
					s: java::util::function::Supplier = || "x",
					c: java::util::function::Consumer = |v| System::out.println(v),
					p: java::util::function::Predicate = |x| x.isEmpty(),
					b: java::util::function::BiFunction = |x, y| x + y,
					conv: Converter = |x| "n" + x,
				}
				
				trait Converter {
					fn convert(&self, x: i32) -> String;
				}
				""");
	}

	// Instance method references use `self`; static targets are receiver-free.
	@Test
	public void canConvertMethodRefsToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					Runnable r1 = this::m;
					Runnable r2 = A::n;
					java.util.function.Supplier<String> s = String::new;
					void m() {}
					static void n() {}
				}
				""", """
				use java::lang::*;

				pub struct A {
					r1: Runnable = self::m,
					r2: Runnable = A::n,
					s: java::util::function::Supplier = String::new,
				}
				
				impl A {
					fn m(&self) {}
				
					fn n() {}
				}
				""");
	}

	@Test
	public void canConvertLambdaReturnSideEffectToRust() {
		// D1: resolvable types print as bare simple names; wrappers unbox (Integer → i32)
		Java2Rust.assertConversion(
			"""
				public class A {
					int x;
					int m() {
						java.util.function.Supplier<Integer> s = () -> {
							x = 1;
							return x;
						};
						return s.get();
					}
				}
				""", """
				pub struct A {
					x: i32,
				}
				
				impl A {
					fn m(&mut self) -> i32 {
						let s: java::util::function::Supplier = || {
							self.x = 1;
							return self.x;
						};
						return s.get();
					}
				}
				""");
	}
}
