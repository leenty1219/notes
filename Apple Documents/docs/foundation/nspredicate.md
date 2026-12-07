---
title: "NSPredicate"
path: /documentation/foundation/nspredicate
url: https://developer.apple.com/documentation/foundation/nspredicate
kind: class
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSPredicate

*Class*

A definition of logical conditions for constraining a search for a fetch or for in-memory filtering.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSPredicate
```

## Overview

Predicates represent logical conditions, which you can use to filter collections of objects. Although it’s common to create predicates directly from instances of [`NSComparisonPredicate`](nscomparisonpredicate.md), [`NSCompoundPredicate`](nscompoundpredicate.md), and [`NSExpression`](nsexpression.md), you often create predicates from a format string that the class methods parse on [`NSPredicate`](nspredicate.md). Examples of predicate format strings include:

- Simple comparisons, such as `grade == "7"` or `firstName like "Juan"`
- Case- and diacritic-insensitive lookups, such as `name contains[cd] "stein"`
- Logical operations, such as `(firstName like "Mei") OR (lastName like "Chen")`
- Temporal range constraints, such as `date between {$YESTERDAY, $TOMORROW}`
- Relational conditions, such as `group.name like "work*"`
- Aggregate operations, such as `@sum.items.price < 1000`

For a complete syntax reference, refer to the [Predicate Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Predicates/AdditionalChapters/Introduction.html#//apple_ref/doc/uid/TP40001789).

You can also create predicates that include variables using the [`evaluate(with:substitutionVariables:)`](nspredicate/evaluate(with_substitutionvariables_)~9a5494.md) method so that you can predefine the predicate before substituting concrete values at runtime.

## Topics

### Creating a Predicate

- [`init(format:argumentArray:)`](nspredicate/init(format_argumentarray_)~a031c4.md) — Creates a predicate by substituting the values in a specified array into a format string and parsing the result.
- [`init(format:arguments:)`](nspredicate/init(format_arguments_)~4e9e4b.md) — Creates a predicate by substituting the values in an argument list into a format string and parsing the result.
- [`init(format:_:)`](nspredicate/init(format___)~6afb4e.md) — Creates a predicate by substituting the values in an argument list into a format string and parsing the result.
- [`init(_:)`](nspredicate/init(__)~00a2b9.md) — Creates a predicate by converting an existing predicate.
- [`withSubstitutionVariables(_:)`](nspredicate/withsubstitutionvariables(__)~9d5643.md) — Returns a copy of the predicate and substitutes the predicates variables with specified values from a specified substitution variables dictionary.
- [`init(value:)`](nspredicate/init(value_)~b6ddcf.md) — Creates and returns a predicate that always evaluates to a specified Boolean value.
- [`init(block:)`](nspredicate/init(block_)~91af9b.md) — Creates a predicate that evaluates using a specified block object and bindings dictionary.
- [`init(fromMetadataQueryString:)`](nspredicate/init(frommetadataquerystring_)~a0f122.md) — Creates a predicate with a metadata query string.

### Evaluating a Predicate

- [`evaluate(with:)`](nspredicate/evaluate(with_)~03a1fe.md) — Returns a Boolean value that indicates whether the specified object matches the conditions that the predicate specifies.
- [`evaluate(with:substitutionVariables:)`](nspredicate/evaluate(with_substitutionvariables_)~9a5494.md) — Returns a Boolean value that indicates whether the specified object matches the conditions that the predicate specifies after substituting in the values from a specified variables dictionary.
- [`allowEvaluation()`](nspredicate/allowevaluation().md) — Forces a securely decoded predicate to allow evaluation.

### Getting a String Representation

- [`predicateFormat`](nspredicate/predicateformat.md) — The predicate’s format string.

### Initializers

- [`init(coder:)`](nspredicate/init(coder_)~4dd5ba.md)

### Instance Methods

- [`allowEvaluation(validator:)`](nspredicate/allowevaluation(validator_)~dacca3.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSComparisonPredicate`](nscomparisonpredicate.md) — A specialized predicate for comparing expressions.
- [`NSCompoundPredicate`](nscompoundpredicate.md) — A specialized predicate that evaluates logical combinations of other predicates.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Filltering

- [`Predicate`](predicate.md) — A logical condition used to test a set of input values for searching or filtering.
- [`PredicateError`](predicateerror.md) — An error thrown while evaluating a predicate.
- [`PredicateCodableConfiguration`](predicatecodableconfiguration.md) — A specification of the expected types and key paths found in an archived predicate.
- [`PredicateCodableKeyPathProviding`](predicatecodablekeypathproviding.md) — A type that provides the expected key paths found in an archived predicate.
- [`PredicateExpression`](predicateexpression.md) — A component expression that makes up part of a predicate.
- [`StandardPredicateExpression`](standardpredicateexpression.md) — A component expression that makes up part of a predicate, and that’s supported by the standard predicate type.
- [`PredicateExpressions`](predicateexpressions.md) — The expressions that make up a predicate.
- [`PredicateBindings`](predicatebindings.md) — A mapping from a predicates’s input variables to their values.
- [`NSExpression`](nsexpression.md) — An expression for use in a comparison predicate.
- [`NSComparisonPredicate`](nscomparisonpredicate.md) — A specialized predicate for comparing expressions.
- [`NSCompoundPredicate`](nscompoundpredicate.md) — A specialized predicate that evaluates logical combinations of other predicates.
