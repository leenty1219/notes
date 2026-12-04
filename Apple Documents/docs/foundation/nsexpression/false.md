---
title: "false"
path: /documentation/foundation/nsexpression/false
url: https://developer.apple.com/documentation/foundation/nsexpression/false
kind: property
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# false

*Instance Property*

An expression to evalutate if a conditional expression’s predicate evaluates to false.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@NSCopying var `false`: NSExpression { get }
```

## Discussion

Accessing this property raises an exception if it isn’t applicable to the expression.

## See Also

### Evaluating an Expression

- [`expressionValue(with:context:)`](expressionvalue(with_context_)~274361.md) — Evaluates an expression using a specified object and context.
- [`allowEvaluation()`](allowevaluation().md) — Forces a securely decoded expression to allow evaluation.
- [`true`](true.md) — An expression to evalutate if a conditional expression’s predicate evaluates to true.
