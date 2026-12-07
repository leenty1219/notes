---
title: "init(format:arguments:)"
path: /documentation/foundation/nsexpression/init(format:arguments:)
url: https://developer.apple.com/documentation/foundation/nsexpression/init(format:arguments:)
kind: init
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(format:arguments:)

*Initializer*

Creates the expression with the specified expression format and arguments list.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(format expressionFormat: String, arguments argList: CVaListPointer)
```

## Parameters

- `expressionFormat`: The expression format.
- `argList`: A list of arguments to be inserted into the `expressionFormat` string. The argument list is terminated by `nil`.

## Return Value

An initialized `NSExpression` object with the specified arguments.

## See Also

### Creating an Expression

- [`init(expressionType:)`](init(expressiontype_)~5d30a8.md) — Creates the expression with the specified expression type.
- [`init(format:argumentArray:)`](init(format_argumentarray_)~a031c4.md) — Creates the expression with the specified expression format and array of arguments.
- [`init(format:_:)`](init(format___)~6afb4e.md) — Creates the expression with the expression format and arguments list you specify.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates an expression by decoding from the coder you specify.
