import org.junit.jupiter.api.Test;

public class MethodRefTest {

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
				pub struct A {
					r1: /* Java */ java::lang::Runnable /**/ = self::m,
					r2: /* Java */ java::lang::Runnable /**/ = A::n,
					s: /* Java */ java::util::function::Supplier /**/ = String::new,
				}
				
				impl A {
					fn m(&self) {}
				
					fn n(&self) {}
				}""");
	}

}
