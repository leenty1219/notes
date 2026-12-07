---
title: "init(leftExpression:rightExpression:modifier:type:options:)"
path: /documentation/foundation/nscomparisonpredicate/init(leftexpression:rightexpression:modifier:type:options:)
url: https://developer.apple.com/documentation/foundation/nscomparisonpredicate/init(leftexpression:rightexpression:modifier:type:options:)
kind: init
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(leftExpression:rightExpression:modifier:type:options:)

*Initializer*

Creates a predicate to a specified type that you form by combining specified left and right expressions using a specified modifier and options.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(leftExpression lhs: NSExpression, rightExpression rhs: NSExpression, modifier: NSComparisonPredicate.Modifier, type: NSComparisonPredicate.Operator, options: NSComparisonPredicate.Options = [])
```

## Parameters

- `lhs`: The left hand expression.
- `rhs`: The right hand expression.
- `modifier`: The modifier to apply.
- `type`: The predicate operator type.
- `options`: The options to apply (see [`NSComparisonPredicate.Options`](options-swift.struct.md)). For no options, pass `0`.

## Return Value

The receiver, initialized to a predicate of type `type` formed by combining the left and right expressions using the `modifier` and `options`.

## See Also

### Creating Comparison Predicates

- [Displaying searchable content by using a search controller](../../uikit/displaying-searchable-content-by-using-a-search-controller.md) — Create a user interface with searchable content in a table view.
- [`init(leftExpression:rightExpression:customSelector:)`](init(leftexpression_rightexpression_customselector_)~4ebc2a.md) — Creates a predicate that you form by combining specified left and right expressions using a specified selector.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates a predicate by decoding from the coder you specify.
