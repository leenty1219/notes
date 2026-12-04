---
title: "allowEvaluation()"
path: /documentation/foundation/nspredicate/allowevaluation()
url: https://developer.apple.com/documentation/foundation/nspredicate/allowevaluation()
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# allowEvaluation()

*Instance Method*

Forces a securely decoded predicate to allow evaluation.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func allowEvaluation()
```

## Discussion

When securely decoding [`NSPredicate`](../nspredicate.md) objects that are encoded using [`NSSecureCoding`](../nssecurecoding.md), evaluation is disabled because it is potentially unsafe to evaluate predicates you get out of an archive.

Before you enable evaluation, you should validate key paths, selectors, and other details to ensure no erroneous or malicious code will be executed. Once you’ve verified the predicate, you can enable the receiver for evaluation by calling [`allowEvaluation()`](allowevaluation().md).

## See Also

### Evaluating a Predicate

- [`evaluate(with:)`](evaluate(with_)~03a1fe.md) — Returns a Boolean value that indicates whether the specified object matches the conditions that the predicate specifies.
- [`evaluate(with:substitutionVariables:)`](evaluate(with_substitutionvariables_)~9a5494.md) — Returns a Boolean value that indicates whether the specified object matches the conditions that the predicate specifies after substituting in the values from a specified variables dictionary.
