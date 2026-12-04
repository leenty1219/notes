---
title: "init(fromMetadataQueryString:)"
path: /documentation/foundation/nspredicate/init(frommetadataquerystring:)
url: https://developer.apple.com/documentation/foundation/nspredicate/init(frommetadataquerystring:)
kind: init
module: Foundation
platforms: "macOS 10.9+"
---

# init(fromMetadataQueryString:)

*Initializer*

Creates a predicate with a metadata query string.

**Availability:** macOS 10.9+

```swift
init?(fromMetadataQueryString queryString: String)
```

## Parameters

- `queryString`: A metadata query string.

## Discussion

For details of the format of the query string, see [File Metadata Query Expression Syntax](https://developer.apple.com/library/archive/documentation/Carbon/Conceptual/SpotlightQuery/Concepts/QueryFormat.html#//apple_ref/doc/uid/TP40001849).

## See Also

### Creating a Predicate

- [`init(format:argumentArray:)`](init(format_argumentarray_)~a031c4.md) — Creates a predicate by substituting the values in a specified array into a format string and parsing the result.
- [`init(format:arguments:)`](init(format_arguments_)~4e9e4b.md) — Creates a predicate by substituting the values in an argument list into a format string and parsing the result.
- [`init(format:_:)`](init(format___)~6afb4e.md) — Creates a predicate by substituting the values in an argument list into a format string and parsing the result.
- [`init(_:)`](init(__)~00a2b9.md) — Creates a predicate by converting an existing predicate.
- [`withSubstitutionVariables(_:)`](withsubstitutionvariables(__)~9d5643.md) — Returns a copy of the predicate and substitutes the predicates variables with specified values from a specified substitution variables dictionary.
- [`init(value:)`](init(value_)~b6ddcf.md) — Creates and returns a predicate that always evaluates to a specified Boolean value.
- [`init(block:)`](init(block_)~91af9b.md) — Creates a predicate that evaluates using a specified block object and bindings dictionary.
