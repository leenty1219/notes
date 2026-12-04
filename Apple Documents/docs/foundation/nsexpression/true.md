---
title: "true"
path: /documentation/foundation/nsexpression/true
url: https://developer.apple.com/documentation/foundation/nsexpression/true
kind: property
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# true

*Instance Property*

An expression to evalutate if a conditional expression’s predicate evaluates to true.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@NSCopying var `true`: NSExpression { get }
```

## Discussion

Accessing this property raises an exception if it isn’t applicable to the expression.

## See Also

### Evaluating an Expression

- [`expressionValue(with:context:)`](expressionvalue(with_context_)~274361.md) — Evaluates an expression using a specified object and context.
- [`allowEvaluation()`](allowevaluation().md) — Forces a securely decoded expression to allow evaluation.
- [`false`](false.md) — An expression to evalutate if a conditional expression’s predicate evaluates to false.
