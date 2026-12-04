---
title: "init(block:)"
path: /documentation/foundation/nspredicate/init(block:)
url: https://developer.apple.com/documentation/foundation/nspredicate/init(block:)
kind: init
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(block:)

*Initializer*

Creates a predicate that evaluates using a specified block object and bindings dictionary.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(block: @escaping (Any?, [String : Any]?) -> Bool)
```

## Parameters

- `block`: The block is applied to the object to be evaluated.

  The block takes two arguments:

  - **evaluatedObject**: The object to be evaluated.
- **bindings**: The substitution variables dictionary. The dictionary must contain key-value pairs for all variables in the receiver.

  The block returns [`true`](../../swift/true.md) if the `evaluatedObject` evaluates to true, otherwise [`false`](../../swift/false.md).

## Return Value

A new predicate by that evaluates objects using `block`.

## Discussion

In macOS 10.6 and later, Core Data supports block-based predicates in the in-memory and atomic stores, but not in the SQLite-based store.

## See Also

### Creating a Predicate

- [`init(format:argumentArray:)`](init(format_argumentarray_)~a031c4.md) — Creates a predicate by substituting the values in a specified array into a format string and parsing the result.
- [`init(format:arguments:)`](init(format_arguments_)~4e9e4b.md) — Creates a predicate by substituting the values in an argument list into a format string and parsing the result.
- [`init(format:_:)`](init(format___)~6afb4e.md) — Creates a predicate by substituting the values in an argument list into a format string and parsing the result.
- [`init(_:)`](init(__)~00a2b9.md) — Creates a predicate by converting an existing predicate.
- [`withSubstitutionVariables(_:)`](withsubstitutionvariables(__)~9d5643.md) — Returns a copy of the predicate and substitutes the predicates variables with specified values from a specified substitution variables dictionary.
- [`init(value:)`](init(value_)~b6ddcf.md) — Creates and returns a predicate that always evaluates to a specified Boolean value.
- [`init(fromMetadataQueryString:)`](init(frommetadataquerystring_)~a0f122.md) — Creates a predicate with a metadata query string.
