---
title: "constantValue"
path: /documentation/foundation/nsexpression/constantvalue
url: https://developer.apple.com/documentation/foundation/nsexpression/constantvalue
kind: property
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# constantValue

*Instance Property*

The constant value of the expression.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var constantValue: Any? { get }
```

## Discussion

Accessing this property raises an exception if it is not applicable to the expression.

## See Also

### Getting Information About an Expression

- [`arguments`](arguments.md) — The arguments for the expression.
- [`collection`](collection.md) — The collection of expressions in an aggregate expression, or the collection element of a subquery expression.
- [`expressionType`](expressiontype-swift.property.md) — The expression type for the expression.
- [`NSExpression.ExpressionType`](expressiontype-swift.enum.md) — Defines the possible types of an expression.
- [`function`](function.md) — The function for the expression.
- [`keyPath`](keypath.md) — The key path for the expression.
- [`operand`](operand.md) — The operand for the expression.
- [`predicate`](predicate.md) — The predicate of a subquery expression.
- [`left`](left.md) — The left expression of an aggregate expression.
- [`right`](right.md) — The right expression of an aggregate expression.
- [`variable`](variable.md) — The variable for the expression.
