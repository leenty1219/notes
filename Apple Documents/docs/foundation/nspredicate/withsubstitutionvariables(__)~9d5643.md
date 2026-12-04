---
title: "withSubstitutionVariables(_:)"
path: /documentation/foundation/nspredicate/withsubstitutionvariables(_:)
url: https://developer.apple.com/documentation/foundation/nspredicate/withsubstitutionvariables(_:)
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# withSubstitutionVariables(_:)

*Instance Method*

Returns a copy of the predicate and substitutes the predicates variables with specified values from a specified substitution variables dictionary.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func withSubstitutionVariables(_ variables: [String : Any]) -> Self
```

## Parameters

- `variables`: The substitution variables dictionary. The dictionary must contain key-value pairs for all variables in the receiver.

## Return Value

A copy of the receiver with the predicate’s variables substituted by values specified in `variables`.

## Discussion

The predicate itself is not modified by this method, so you can reuse it for any number of substitutions.

## See Also

### Creating a Predicate

- [`init(format:argumentArray:)`](init(format_argumentarray_)~a031c4.md) — Creates a predicate by substituting the values in a specified array into a format string and parsing the result.
- [`init(format:arguments:)`](init(format_arguments_)~4e9e4b.md) — Creates a predicate by substituting the values in an argument list into a format string and parsing the result.
- [`init(format:_:)`](init(format___)~6afb4e.md) — Creates a predicate by substituting the values in an argument list into a format string and parsing the result.
- [`init(_:)`](init(__)~00a2b9.md) — Creates a predicate by converting an existing predicate.
- [`init(value:)`](init(value_)~b6ddcf.md) — Creates and returns a predicate that always evaluates to a specified Boolean value.
- [`init(block:)`](init(block_)~91af9b.md) — Creates a predicate that evaluates using a specified block object and bindings dictionary.
- [`init(fromMetadataQueryString:)`](init(frommetadataquerystring_)~a0f122.md) — Creates a predicate with a metadata query string.
