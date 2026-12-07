---
title: "operand"
path: /documentation/foundation/nsexpression/operand
url: https://developer.apple.com/documentation/foundation/nsexpression/operand
kind: property
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# operand

*Instance Property*

The operand for the expression.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@NSCopying var operand: NSExpression { get }
```

## Discussion

The operand for an expression is the object on which the expression’s selector or block will be invoked. The object is the result of evaluating a key path or one of the defined functions. Accessing this property raises an exception if it is not applicable to the expression.

## See Also

### Getting Information About an Expression

- [`arguments`](arguments.md) — The arguments for the expression.
- [`collection`](collection.md) — The collection of expressions in an aggregate expression, or the collection element of a subquery expression.
- [`constantValue`](constantvalue.md) — The constant value of the expression.
- [`expressionType`](expressiontype-swift.property.md) — The expression type for the expression.
- [`NSExpression.ExpressionType`](expressiontype-swift.enum.md) — Defines the possible types of an expression.
- [`function`](function.md) — The function for the expression.
- [`keyPath`](keypath.md) — The key path for the expression.
- [`predicate`](predicate.md) — The predicate of a subquery expression.
- [`left`](left.md) — The left expression of an aggregate expression.
- [`right`](right.md) — The right expression of an aggregate expression.
- [`variable`](variable.md) — The variable for the expression.
