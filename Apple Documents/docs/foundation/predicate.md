---
title: "Predicate"
path: /documentation/foundation/predicate
url: https://developer.apple.com/documentation/foundation/predicate
kind: struct
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# Predicate

*Structure*

A logical condition used to test a set of input values for searching or filtering.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct Predicate<each Input>
```

## Overview

A predicate is a logical condition that evaluates to a Boolean value (true or false).  You use predicates for operations like filtering a collection or searching for matching elements.

To create a predicate, use the `Predicate(_:)` macro.  For example:

```swift
let messagePredicate = #Predicate<Message> { message in
    message.length < 100 && message.sender == "Jeremy"
}
```

In the example above, the closure that contains the predicate’s conditions takes one argument — the value being tested. Even though you write the predicate using a closure, the macro transforms that closure into a predicate when you compile. The code in the closure isn’t run as part of your program.

In the predicate’s definition, you can use the following operations:

- Arithmetic (`+`, `-`, `*`, `/`, `%`)
- Unary minus (`-`)
- Range (`...`, `..<`)
- Comparison (`<`, `<=`, `>`, `>=`, `==`, `!=`)
- Ternary conditional (`?:`)
- Conditional expressions
- Boolean logic (`&&`, `||`, `!`)
- Swift optionals (`?`, `??`, `!`, `flatMap(_:)`, `if`-`let` expressions)
- Types (`as`, `as?`, `as!`, `is`)
- Sequence operations (`allSatisfy()`, `filter()`, `contains()`, `contains(where:)`, `starts(with:)`, `max()`, `min()`)
- Subscript and member access (`[]`, `.`)
- String comparisons (`contains(_:)`, `localizedStandardContains(_:)`, `caseInsensitiveCompare(_:)`, `localizedCompare(_:)`)

A predicate can’t contain any nested declarations, use any flow control such as `for` loops, or modify variables from its enclosing scope. However, it can refer to constants that are in scope.

To express more complex queries, you can nest expressions in the predicate:

```swift
let messagePredicate = #Predicate<Message> { message in
    message.recipients.contains {
        $0.firstName == message.sender.firstName
    }
}
```

You can safely encode and decode predicates, pass predicates across concurrency boundaries, and load a predicate from a file. To define a list of types and key paths that are allowed when reading an archived predicate, use [`PredicateCodableConfiguration`](predicatecodableconfiguration.md).

You can transform a predicate into another representation — for example, to express a predicate in another query language, or to create a modified predicate — using the [`expression`](predicate/expression.md) property.

## Topics

### Inspecting and transforming a predicate

- [`expression`](predicate/expression.md) — The component expressions of the predicate.

### Initializers

- [`init(_:)`](predicate/init(__)~00a2b9.md)
- [`init(all:)`](predicate/init(all_)~560971.md)
- [`init(any:)`](predicate/init(any_)~cfc088.md)

### Instance Properties

- [`variable`](predicate/variable.md)

### Instance Methods

- [`evaluate(_:)`](predicate/evaluate(__)~2818c7.md)

### Type Properties

- [`false`](predicate/false.md)
- [`true`](predicate/true.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`DecodableWithConfiguration`](decodablewithconfiguration.md) — A protocol for types that support decoding when supplied with an additional configuration type.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`EncodableWithConfiguration`](encodablewithconfiguration.md) — A protocol for types that support encoding when supplied with an additional configuration type.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Filltering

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
- [`NSCompoundPredicate`](nscompoundpredicate.md) — A specialized predicate that evaluates logical combinations of other predicates.
