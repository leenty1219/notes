---
title: "init(format:argumentArray:)"
path: /documentation/foundation/nsexpression/init(format:argumentarray:)
url: https://developer.apple.com/documentation/foundation/nsexpression/init(format:argumentarray:)
kind: init
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(format:argumentArray:)

*Initializer*

Creates the expression with the specified expression format and array of arguments.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(format expressionFormat: String, argumentArray arguments: [Any])
```

## Parameters

- `expressionFormat`: The expression format.
- `arguments`: An array of arguments to be used with the `expressionFormat` string.

## Return Value

An initialized `NSExpression` object with the specified arguments.

## See Also

### Creating an Expression

- [`init(expressionType:)`](init(expressiontype_)~5d30a8.md) — Creates the expression with the specified expression type.
- [`init(format:arguments:)`](init(format_arguments_)~4e9e4b.md) — Creates the expression with the specified expression format and arguments list.
- [`init(format:_:)`](init(format___)~6afb4e.md) — Creates the expression with the expression format and arguments list you specify.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates an expression by decoding from the coder you specify.
