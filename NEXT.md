# Next Tasks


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
