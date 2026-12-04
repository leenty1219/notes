---
title: "init(value:)"
path: /documentation/foundation/nspredicate/init(value:)
url: https://developer.apple.com/documentation/foundation/nspredicate/init(value:)
kind: init
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(value:)

*Initializer*

Creates and returns a predicate that always evaluates to a specified Boolean value.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(value: Bool)
```

## Parameters

- `value`: The Boolean value to which the new predicate should evaluate.

## Return Value

A predicate that always evaluates to `value`.

## See Also

### Creating a Predicate

- [`init(format:argumentArray:)`](init(format_argumentarray_)~a031c4.md) — Creates a predicate by substituting the values in a specified array into a format string and parsing the result.
- [`init(format:arguments:)`](init(format_arguments_)~4e9e4b.md) — Creates a predicate by substituting the values in an argument list into a format string and parsing the result.
- [`init(format:_:)`](init(format___)~6afb4e.md) — Creates a predicate by substituting the values in an argument list into a format string and parsing the result.
- [`init(_:)`](init(__)~00a2b9.md) — Creates a predicate by converting an existing predicate.
- [`withSubstitutionVariables(_:)`](withsubstitutionvariables(__)~9d5643.md) — Returns a copy of the predicate and substitutes the predicates variables with specified values from a specified substitution variables dictionary.
- [`init(block:)`](init(block_)~91af9b.md) — Creates a predicate that evaluates using a specified block object and bindings dictionary.
- [`init(fromMetadataQueryString:)`](init(frommetadataquerystring_)~a0f122.md) — Creates a predicate with a metadata query string.
