---
title: "expressionType"
path: /documentation/foundation/nsexpression/expressiontype-swift.property
url: https://developer.apple.com/documentation/foundation/nsexpression/expressiontype-swift.property
kind: property
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# expressionType

*Instance Property*

The expression type for the expression.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var expressionType: NSExpression.ExpressionType { get }
```

## Discussion

Accessing this property raises an exception if it is not applicable to the expression.

## See Also

### Getting Information About an Expression

- [`arguments`](arguments.md) — The arguments for the expression.
- [`collection`](collection.md) — The collection of expressions in an aggregate expression, or the collection element of a subquery expression.
- [`constantValue`](constantvalue.md) — The constant value of the expression.
- [`NSExpression.ExpressionType`](expressiontype-swift.enum.md) — Defines the possible types of an expression.
- [`function`](function.md) — The function for the expression.
- [`keyPath`](keypath.md) — The key path for the expression.
- [`operand`](operand.md) — The operand for the expression.
- [`predicate`](predicate.md) — The predicate of a subquery expression.
- [`left`](left.md) — The left expression of an aggregate expression.
- [`right`](right.md) — The right expression of an aggregate expression.
- [`variable`](variable.md) — The variable for the expression.
