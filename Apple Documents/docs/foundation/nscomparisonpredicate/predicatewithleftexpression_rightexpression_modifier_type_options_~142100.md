---
title: "predicateWithLeftExpression:rightExpression:modifier:type:options:"
path: /documentation/foundation/nscomparisonpredicate/predicatewithleftexpression:rightexpression:modifier:type:options:
url: https://developer.apple.com/documentation/foundation/nscomparisonpredicate/predicatewithleftexpression:rightexpression:modifier:type:options:
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# predicateWithLeftExpression:rightExpression:modifier:type:options:

*Type Method*

Creates and returns a predicate of a given type formed by combining given left and right expressions using a given modifier and options.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (NSComparisonPredicate *) predicateWithLeftExpression:(NSExpression *) lhs rightExpression:(NSExpression *) rhs modifier:(NSComparisonPredicateModifier) modifier type:(NSPredicateOperatorType) type options:(NSComparisonPredicateOptions) options;
```

## Parameters

- `lhs`: The left hand expression.
- `rhs`: The right hand expression.
- `modifier`: The modifier to apply.
- `type`: The predicate operator type.
- `options`: The options to apply (see [`NSComparisonPredicate.Options`](options-swift.struct.md)). For no options, pass `0`.

## Return Value

A new predicate of type `type` formed by combining the given left and right expressions using the `modifier` and `options`.

## See Also

### Creating Comparison Predicates

- [Displaying searchable content by using a search controller](../../uikit/displaying-searchable-content-by-using-a-search-controller.md) — Create a user interface with searchable content in a table view.
- [`predicateWithLeftExpression:rightExpression:customSelector:`](predicatewithleftexpression_rightexpression_customselector_~35f725.md) — Returns a new predicate formed by combining the left and right expressions using a given selector.
- [`init(leftExpression:rightExpression:customSelector:)`](init(leftexpression_rightexpression_customselector_)~4ebc2a.md) — Creates a predicate that you form by combining specified left and right expressions using a specified selector.
- [`init(leftExpression:rightExpression:modifier:type:options:)`](init(leftexpression_rightexpression_modifier_type_options_)~2a4b2a.md) — Creates a predicate to a specified type that you form by combining specified left and right expressions using a specified modifier and options.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates a predicate by decoding from the coder you specify.
