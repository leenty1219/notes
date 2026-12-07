---
title: "expressionWithFormat:"
path: /documentation/foundation/nsexpression/expressionwithformat:
url: https://developer.apple.com/documentation/foundation/nsexpression/expressionwithformat:
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# expressionWithFormat:

*Type Method*

Creates the expression with the specified expression arguments.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (NSExpression *) expressionWithFormat:(NSString *) expressionFormat;
```

## Parameters

- `expressionFormat`: The expression format.

## Return Value

An initialized `NSExpression` object with the specified format.

## Discussion

After `expressionFormat`, pass a comma-separated list of arguments to substitute into format as variadic arguments. The list is terminated by `nil`.

## See Also

### Creating an Expression

- [`init(expressionType:)`](init(expressiontype_)~5d30a8.md) — Creates the expression with the specified expression type.
- [`init(format:argumentArray:)`](init(format_argumentarray_)~a031c4.md) — Creates the expression with the specified expression format and array of arguments.
- [`init(format:arguments:)`](init(format_arguments_)~4e9e4b.md) — Creates the expression with the specified expression format and arguments list.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates an expression by decoding from the coder you specify.
