---
title: "NSRegularExpression.MatchingFlags"
path: /documentation/foundation/nsregularexpression/matchingflags
url: https://developer.apple.com/documentation/foundation/nsregularexpression/matchingflags
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSRegularExpression.MatchingFlags

*Structure*

Set by the Block as the matching progresses, completes, or fails. Used by the method [`enumerateMatches(in:options:range:using:)`](enumeratematches(in_options_range_using_)~a0ee78.md).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct MatchingFlags
```

## Topics

### Constants

- [`progress`](matchingflags/progress.md) — Set when the Block is called to report progress during a long-running match operation.
- [`completed`](matchingflags/completed.md) — Set when the Block is called after matching has completed.
- [`hitEnd`](matchingflags/hitend.md) — Set when the current match operation reached the end of the search range.
- [`requiredEnd`](matchingflags/requiredend.md) — Set when the current match depended on the location of the end of the search range.
- [`internalError`](matchingflags/internalerror.md) — Set when matching failed due to an internal error.

### Initializers

- [`init(rawValue:)`](matchingflags/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Constants

- [`NSRegularExpression.Options`](options-swift.struct.md) — These constants define the regular expression options. These constants are used by the property [`options`](options-swift.property.md), [`regularExpressionWithPattern:options:error:`](regularexpressionwithpattern_options_error_~96c014.md...
- [`NSRegularExpression.MatchingOptions`](matchingoptions.md) — The matching options constants specify the reporting, completion and matching rules to the expression matching methods. These constants are used by all methods that search for, or replace values, using a regular expression.
