---
title: "init(_:)"
path: /documentation/foundation/nspredicate/init(_:)
url: https://developer.apple.com/documentation/foundation/nspredicate/init(_:)
kind: init
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(_:)

*Initializer*

Creates a predicate by converting an existing predicate.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
convenience init?<Input>(_ predicate: Predicate<Input>) where Input : NSObject
```

## Parameters

- `predicate`: The predicate to convert.

## Return Value

The converted predicate, or `nil` if conversion fails.

## Discussion

Only a subset of predicates that can be expressed by [`Predicate`](../predicate.md) are convertible to [`NSPredicate`](../nspredicate.md). Predicates that include operations like the following can’t be converted:

- Accessing key paths for properties that aren’t exposed to the Objective-C runtime.
- Capturing values of types that aren’t supported by `NSPredicate`, like custom Swift structures.
- Using some functions or operators, like performing collection operations on a nonstring value.

## See Also

### Creating a Predicate

- [`init(format:argumentArray:)`](init(format_argumentarray_)~a031c4.md) — Creates a predicate by substituting the values in a specified array into a format string and parsing the result.
- [`init(format:arguments:)`](init(format_arguments_)~4e9e4b.md) — Creates a predicate by substituting the values in an argument list into a format string and parsing the result.
- [`init(format:_:)`](init(format___)~6afb4e.md) — Creates a predicate by substituting the values in an argument list into a format string and parsing the result.
- [`withSubstitutionVariables(_:)`](withsubstitutionvariables(__)~9d5643.md) — Returns a copy of the predicate and substitutes the predicates variables with specified values from a specified substitution variables dictionary.
- [`init(value:)`](init(value_)~b6ddcf.md) — Creates and returns a predicate that always evaluates to a specified Boolean value.
- [`init(block:)`](init(block_)~91af9b.md) — Creates a predicate that evaluates using a specified block object and bindings dictionary.
- [`init(fromMetadataQueryString:)`](init(frommetadataquerystring_)~a0f122.md) — Creates a predicate with a metadata query string.
