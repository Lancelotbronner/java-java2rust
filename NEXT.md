# Next Tasks


## Re-run the corpus with the sources jars that are missing today, then cut the remaining noise

The corpus command only registers `javaparser-core` and `commons-lang3` sources, so `javaparser-symbol-solver-core` and `picocli` types resolve but are never transpiled — part of the 1,208 diagnostics comes from that. Both `-sources.jar`s are in the local Maven repository. Re-run the corpus with them added, regenerate the log, and fix what is now quick: the categories that disappear for the wrong reason (silently transpiling more code) and the ones that shrink. Add tests for whatever behaviour changes. Update the README's generation command and `STDERR.md`'s measuring recipe if the corpus changes.

## Shrink the baseline failure set

The recorded baseline is 23 failures: 19 pins that still expect the JDK aliases `185b885` cleared (those types now print as `java::` crate paths), 2 that expect a trailing-underscore keyword (`loop_` / `in_`) where `r#loop` / `r#in` is printed, 2 that expect mapped generic arguments (`Function<i32, i32>` vs `Function<Integer, Integer>`). Re-pin the ones where the current output is the intended model and fix the generator where it is not — `tests/Coverage.md` says which side is intended, so check it before touching a pin. The failure set must shrink, never move to new names.

## Bug: Some static functions are no longer called with `::` 

See `generated/commons_lang3/src/org/apache/commons/lang3/builder/diff_builder.rs`:

```diff
-	return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils::to_object(lhs), || ArrayUtils.to_object(rhs), [Byte; _].class) };
+	return if self.equals || Arrays::equals(lhs, rhs) { self } else { self.add(field_name, || ArrayUtils.to_object(lhs), || ArrayUtils.to_object(rhs), [Byte; _].class) };
```

The correct answer is `ArrayUtils::to_object` in **both** expressions, so it was already half-broken before.

## Bug: Some impl methods print `null` values

See the diff from `generated/commons_lang3/src/org/apache/commons/lang3/builder/diff.rs` where these `null` obviously come from the transpiler.

```diff
-	fn apply(&self, function: null)nullnull
+	fn apply(&self, function: null)null { function.apply(&self.get_key(), &self.get_value()) }
```

It again seems like it was broken before-hand.
