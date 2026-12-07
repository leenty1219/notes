---
title: "PredicateError"
path: /documentation/foundation/predicateerror
url: https://developer.apple.com/documentation/foundation/predicateerror
kind: struct
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# PredicateError

*Structure*

An error thrown while evaluating a predicate.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct PredicateError
```

## Topics

### Errors

- [`forceCastFailure`](predicateerror/forcecastfailure.md)
- [`forceUnwrapFailure`](predicateerror/forceunwrapfailure.md)
- [`invalidInput`](predicateerror/invalidinput.md)
- [`undefinedVariable`](predicateerror/undefinedvariable.md)

## Relationships

### Conforms To

- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Filltering

- [`Predicate`](predicate.md) — A logical condition used to test a set of input values for searching or filtering.
- [`PredicateCodableConfiguration`](predicatecodableconfiguration.md) — A specification of the expected types and key paths found in an archived predicate.
- [`PredicateCodableKeyPathProviding`](predicatecodablekeypathproviding.md) — A type that provides the expected key paths found in an archived predicate.
- [`PredicateExpression`](predicateexpression.md) — A component expression that makes up part of a predicate.
- [`StandardPredicateExpression`](standardpredicateexpression.md) — A component expression that makes up part of a predicate, and that’s supported by the standard predicate type.
- [`PredicateExpressions`](predicateexpressions.md) — The expressions that make up a predicate.
- [`PredicateBindings`](predicatebindings.md) — A mapping from a predicates’s input variables to their values.
- [`NSPredicate`](nspredicate.md) — A definition of logical conditions for constraining a search for a fetch or for in-memory filtering.
- [`NSExpression`](nsexpression.md) — An expression for use in a comparison predicate.
- [`NSComparisonPredicate`](nscomparisonpredicate.md) — A specialized predicate for comparing expressions.
- [`NSCompoundPredicate`](nscompoundpredicate.md) — A specialized predicate that evaluates logical combinations of other predicates.
