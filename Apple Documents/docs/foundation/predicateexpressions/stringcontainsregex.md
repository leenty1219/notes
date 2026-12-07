---
title: "PredicateExpressions.StringContainsRegex"
path: /documentation/foundation/predicateexpressions/stringcontainsregex
url: https://developer.apple.com/documentation/foundation/predicateexpressions/stringcontainsregex
kind: struct
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# PredicateExpressions.StringContainsRegex

*Structure*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
struct StringContainsRegex<Subject, Regex> where Subject : PredicateExpression, Regex : PredicateExpression, Subject.Output : BidirectionalCollection, Regex.Output : RegexComponent, Subject.Output.SubSequence == Substring
```

## Topics

### Initializers

- [`init(subject:regex:)`](stringcontainsregex/init(subject_regex_)~90bd89.md)

### Instance Properties

- [`regex`](stringcontainsregex/regex.md)
- [`subject`](stringcontainsregex/subject.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`PredicateExpression`](../predicateexpression.md) — A component expression that makes up part of a predicate.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`StandardPredicateExpression`](../standardpredicateexpression.md) — A component expression that makes up part of a predicate, and that’s supported by the standard predicate type.
