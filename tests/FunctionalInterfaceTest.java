import org.junit.jupiter.api.Test;

public class FunctionalInterfaceTest {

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
				pub struct A {
					s: /* Java */ java::util::function::Supplier /**/ = || "x",
					c: /* Java */ java::util::function::Consumer /**/ = |v| System::out.println(v),
					p: /* Java */ java::util::function::Predicate /**/ = |x| x.isEmpty(),
					b: /* Java */ java::util::function::BiFunction /**/ = |x, y| x + y,
					conv: crate::Converter = |x| "n" + x,
				}
				
				trait Converter {
					fn convert(&self, x: i32) -> String;
				}""");
	}

}
