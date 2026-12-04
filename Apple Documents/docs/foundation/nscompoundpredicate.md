---
title: "NSCompoundPredicate"
path: /documentation/foundation/nscompoundpredicate
url: https://developer.apple.com/documentation/foundation/nscompoundpredicate
kind: class
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSCompoundPredicate

*Class*

A specialized predicate that evaluates logical combinations of other predicates.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSCompoundPredicate
```

## Overview

Use [`NSCompoundPredicate`](nscompoundpredicate.md) to create an `AND` or `OR` compound predicate of one or more other predicates, or the `NOT` of a single predicate. For the logical `AND` and `OR` operations:

- An `AND` predicate with no subpredicates evaluates to [`true`](../swift/true.md).
- An `OR` predicate with no subpredicates evaluates to [`false`](../swift/false.md).
- A compound predicate with one or more subpredicates evaluates to the truth of its subpredicates.

## Topics

### Creating Compound Predicates

- [`init(andPredicateWithSubpredicates:)`](nscompoundpredicate/init(andpredicatewithsubpredicates_)~17ae86.md) — Returns a new predicate that you form using an AND operation on the predicates in a specified array.
- [`init(notPredicateWithSubpredicate:)`](nscompoundpredicate/init(notpredicatewithsubpredicate_)~e408f1.md) — Returns a new predicate that you form using a NOT operation on a specified predicate.
- [`init(orPredicateWithSubpredicates:)`](nscompoundpredicate/init(orpredicatewithsubpredicates_)~56cbe1.md) — Returns a new predicate that you form using an OR operation on the predicates in a specified array.
- [`init(type:subpredicates:)`](nscompoundpredicate/init(type_subpredicates_)~7e58a2.md) — Returns the receiver that a specified type initializes using predicates from a specified array.
- [`init(coder:)`](nscompoundpredicate/init(coder_)~4dd5ba.md) — Creates a predicate by decoding from the coder you specify.

### Getting Information About a Compound Predicate

- [`compoundPredicateType`](nscompoundpredicate/compoundpredicatetype.md) — The predicate type for the receiver.
- [`subpredicates`](nscompoundpredicate/subpredicates.md) — The receiver’s subpredicates.
- [`NSCompoundPredicate.LogicalType`](nscompoundpredicate/logicaltype.md) — Constants that describe the possible types of a compound predicate.

## Relationships

### Inherits From

- [`NSPredicate`](nspredicate.md) — A definition of logical conditions for constraining a search for a fetch or for in-memory filtering.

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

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
- [`NSPredicate`](nspredicate.md) — A definition of logical conditions for constraining a search for a fetch or for in-memory filtering.
- [`NSExpression`](nsexpression.md) — An expression for use in a comparison predicate.
- [`NSComparisonPredicate`](nscomparisonpredicate.md) — A specialized predicate for comparing expressions.
