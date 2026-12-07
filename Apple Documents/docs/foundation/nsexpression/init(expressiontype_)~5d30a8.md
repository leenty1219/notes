---
title: "init(expressionType:)"
path: /documentation/foundation/nsexpression/init(expressiontype:)
url: https://developer.apple.com/documentation/foundation/nsexpression/init(expressiontype:)
kind: init
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(expressionType:)

*Initializer*

Creates the expression with the specified expression type.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(expressionType type: NSExpression.ExpressionType)
```

## Parameters

- `type`: The type of the new expression, as defined by [`NSExpression.ExpressionType`](expressiontype-swift.enum.md).

## Return Value

An initialized `NSExpression` object of the type `type`.

## Discussion

This method is the designated initializer for `NSExpression`.

## See Also

### Related Documentation

- [Predicate Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Predicates/AdditionalChapters/Introduction.html#//apple_ref/doc/uid/TP40001789)

### Creating an Expression

- [`init(format:argumentArray:)`](init(format_argumentarray_)~a031c4.md) — Creates the expression with the specified expression format and array of arguments.
- [`init(format:arguments:)`](init(format_arguments_)~4e9e4b.md) — Creates the expression with the specified expression format and arguments list.
- [`init(format:_:)`](init(format___)~6afb4e.md) — Creates the expression with the expression format and arguments list you specify.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates an expression by decoding from the coder you specify.
