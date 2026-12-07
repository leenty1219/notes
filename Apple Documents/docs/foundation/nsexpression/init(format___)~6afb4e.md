---
title: "init(format:_:)"
path: /documentation/foundation/nsexpression/init(format:_:)
url: https://developer.apple.com/documentation/foundation/nsexpression/init(format:_:)
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(format:_:)

*Initializer*

Creates the expression with the expression format and arguments list you specify.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(format expressionFormat: String, _ args: any CVarArg...)
```

## Parameters

- `expressionFormat`: The expression format.
- `args`: A list of arguments to insert into the `expressionFormat` string.

## See Also

### Creating an Expression

- [`init(expressionType:)`](init(expressiontype_)~5d30a8.md) — Creates the expression with the specified expression type.
- [`init(format:argumentArray:)`](init(format_argumentarray_)~a031c4.md) — Creates the expression with the specified expression format and array of arguments.
- [`init(format:arguments:)`](init(format_arguments_)~4e9e4b.md) — Creates the expression with the specified expression format and arguments list.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates an expression by decoding from the coder you specify.
