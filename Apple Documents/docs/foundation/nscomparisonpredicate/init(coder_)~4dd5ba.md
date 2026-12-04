---
title: "init(coder:)"
path: /documentation/foundation/nscomparisonpredicate/init(coder:)
url: https://developer.apple.com/documentation/foundation/nscomparisonpredicate/init(coder:)
kind: init
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(coder:)

*Initializer*

Creates a predicate by decoding from the coder you specify.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(coder: NSCoder)
```

## Parameters

- `coder`: The coder to read data from.

## See Also

### Creating Comparison Predicates

- [Displaying searchable content by using a search controller](../../uikit/displaying-searchable-content-by-using-a-search-controller.md) — Create a user interface with searchable content in a table view.
- [`init(leftExpression:rightExpression:customSelector:)`](init(leftexpression_rightexpression_customselector_)~4ebc2a.md) — Creates a predicate that you form by combining specified left and right expressions using a specified selector.
- [`init(leftExpression:rightExpression:modifier:type:options:)`](init(leftexpression_rightexpression_modifier_type_options_)~2a4b2a.md) — Creates a predicate to a specified type that you form by combining specified left and right expressions using a specified modifier and options.
