---
title: "evaluate(with:substitutionVariables:)"
path: /documentation/foundation/nspredicate/evaluate(with:substitutionvariables:)
url: https://developer.apple.com/documentation/foundation/nspredicate/evaluate(with:substitutionvariables:)
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# evaluate(with:substitutionVariables:)

*Instance Method*

Returns a Boolean value that indicates whether the specified object matches the conditions that the predicate specifies after substituting in the values from a specified variables dictionary.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func evaluate(with object: Any?, substitutionVariables bindings: [String : Any]?) -> Bool
```

## Parameters

- `object`: The object against which to evaluate the predicate.
- `bindings`: The substitution variables dictionary. The dictionary must contain key-value pairs for all variables in the predicate.

## Return Value

[`true`](../../swift/true.md) if `object` matches the conditions specified by the predicate after substituting in the values in `bindings` for any replacement tokens, otherwise [`false`](../../swift/false.md).

## Discussion

This method returns the same result as the two step process of first invoking [`withSubstitutionVariables(_:)`](withsubstitutionvariables(__)~9d5643.md) on the predicate and then invoking [`evaluate(with:)`](evaluate(with_)~03a1fe.md) on the returned value. This method is optimized for situations which require repeatedly evaluating a predicate with substitution variables with different variable substitutions.

## See Also

### Evaluating a Predicate

- [`evaluate(with:)`](evaluate(with_)~03a1fe.md) — Returns a Boolean value that indicates whether the specified object matches the conditions that the predicate specifies.
- [`allowEvaluation()`](allowevaluation().md) — Forces a securely decoded predicate to allow evaluation.
