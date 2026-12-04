---
title: "NSComparisonPredicate"
path: /documentation/foundation/nscomparisonpredicate
url: https://developer.apple.com/documentation/foundation/nscomparisonpredicate
kind: class
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSComparisonPredicate

*Class*

A specialized predicate for comparing expressions.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSComparisonPredicate
```

## Overview

Use comparison predicates to compare the results of two expressions. You create a comparison predicate with an operator, a left expression, and a right expression, and use instances of the [`NSExpression`](nsexpression.md) class to represent those expressions. When you evaluate the predicate, it returns a `BOOL` value as the result of invoking the operator with the results of evaluating the expressions.

## Topics

### Creating Comparison Predicates

- [Displaying searchable content by using a search controller](../uikit/displaying-searchable-content-by-using-a-search-controller.md) — Create a user interface with searchable content in a table view.
- [`init(leftExpression:rightExpression:customSelector:)`](nscomparisonpredicate/init(leftexpression_rightexpression_customselector_)~4ebc2a.md) — Creates a predicate that you form by combining specified left and right expressions using a specified selector.
- [`init(leftExpression:rightExpression:modifier:type:options:)`](nscomparisonpredicate/init(leftexpression_rightexpression_modifier_type_options_)~2a4b2a.md) — Creates a predicate to a specified type that you form by combining specified left and right expressions using a specified modifier and options.
- [`init(coder:)`](nscomparisonpredicate/init(coder_)~4dd5ba.md) — Creates a predicate by decoding from the coder you specify.

### Getting Information About a Comparison Predicate

- [`comparisonPredicateModifier`](nscomparisonpredicate/comparisonpredicatemodifier.md) — The comparison predicate modifier for the receiver.
- [`NSComparisonPredicate.Modifier`](nscomparisonpredicate/modifier.md) — Constants that describe the possible types of modifier for a comparison predicate.
- [`customSelector`](nscomparisonpredicate/customselector.md) — The selector for the receiver.
- [`rightExpression`](nscomparisonpredicate/rightexpression.md) — The right expression for the receiver.
- [`leftExpression`](nscomparisonpredicate/leftexpression.md) — The left expression for the receiver.
- [`options`](nscomparisonpredicate/options-swift.property.md) — The options to use for the receiver.
- [`NSComparisonPredicate.Options`](nscomparisonpredicate/options-swift.struct.md) — Constants that describe the possible types of string comparison for comparison predicates.
- [`predicateOperatorType`](nscomparisonpredicate/predicateoperatortype.md) — The predicate type for the receiver.
- [`NSComparisonPredicate.Operator`](nscomparisonpredicate/operator.md) — Defines the type of comparison for a comparison predicate.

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
- [`NSCompoundPredicate`](nscompoundpredicate.md) — A specialized predicate that evaluates logical combinations of other predicates.
