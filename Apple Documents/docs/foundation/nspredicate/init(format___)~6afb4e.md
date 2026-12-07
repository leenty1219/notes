---
title: "init(format:_:)"
path: /documentation/foundation/nspredicate/init(format:_:)
url: https://developer.apple.com/documentation/foundation/nspredicate/init(format:_:)
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(format:_:)

*Initializer*

Creates a predicate by substituting the values in an argument list into a format string and parsing the result.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(format predicateFormat: String, _ args: any CVarArg...)
```

## Parameters

- `predicateFormat`: The format string for the new predicate.
- `args`: The arguments to substitute into `predicateFormat`.

## See Also

### Creating a Predicate

- [`init(format:argumentArray:)`](init(format_argumentarray_)~a031c4.md) — Creates a predicate by substituting the values in a specified array into a format string and parsing the result.
- [`init(format:arguments:)`](init(format_arguments_)~4e9e4b.md) — Creates a predicate by substituting the values in an argument list into a format string and parsing the result.
- [`init(_:)`](init(__)~00a2b9.md) — Creates a predicate by converting an existing predicate.
- [`withSubstitutionVariables(_:)`](withsubstitutionvariables(__)~9d5643.md) — Returns a copy of the predicate and substitutes the predicates variables with specified values from a specified substitution variables dictionary.
- [`init(value:)`](init(value_)~b6ddcf.md) — Creates and returns a predicate that always evaluates to a specified Boolean value.
- [`init(block:)`](init(block_)~91af9b.md) — Creates a predicate that evaluates using a specified block object and bindings dictionary.
- [`init(fromMetadataQueryString:)`](init(frommetadataquerystring_)~a0f122.md) — Creates a predicate with a metadata query string.
