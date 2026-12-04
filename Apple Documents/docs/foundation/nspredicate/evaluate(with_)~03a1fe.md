---
title: "evaluate(with:)"
path: /documentation/foundation/nspredicate/evaluate(with:)
url: https://developer.apple.com/documentation/foundation/nspredicate/evaluate(with:)
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# evaluate(with:)

*Instance Method*

Returns a Boolean value that indicates whether the specified object matches the conditions that the predicate specifies.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func evaluate(with object: Any?) -> Bool
```

## Parameters

- `object`: The object against which to evaluate the predicate.

## Return Value

[`true`](../../swift/true.md) if `object` matches the conditions specified by the predicate, otherwise [`false`](../../swift/false.md).

## See Also

### Evaluating a Predicate

- [`evaluate(with:substitutionVariables:)`](evaluate(with_substitutionvariables_)~9a5494.md) — Returns a Boolean value that indicates whether the specified object matches the conditions that the predicate specifies after substituting in the values from a specified variables dictionary.
- [`allowEvaluation()`](allowevaluation().md) — Forces a securely decoded predicate to allow evaluation.
