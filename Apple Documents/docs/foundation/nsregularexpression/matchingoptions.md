---
title: "NSRegularExpression.MatchingOptions"
path: /documentation/foundation/nsregularexpression/matchingoptions
url: https://developer.apple.com/documentation/foundation/nsregularexpression/matchingoptions
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSRegularExpression.MatchingOptions

*Structure*

The matching options constants specify the reporting, completion and matching rules to the expression matching methods. These constants are used by all methods that search for, or replace values, using a regular expression.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct MatchingOptions
```

## Topics

### Constants

- [`reportProgress`](matchingoptions/reportprogress.md) — Call the Block periodically during long-running match operations. This option has no effect for methods other than [`enumerateMatches(in:options:range:using:)`](enumeratematches(in_options_range_using_)~a0ee78.md). See [`enumerateMatches...
- [`reportCompletion`](matchingoptions/reportcompletion.md) — Call the Block once after the completion of any matching. This option has no effect for methods other than [`enumerateMatches(in:options:range:using:)`](enumeratematches(in_options_range_using_)~a0ee78.md). See [`enumerateMatches(in:opti...
- [`anchored`](matchingoptions/anchored.md) — Specifies that matches are limited to those at the start of the search range. See [`enumerateMatches(in:options:range:using:)`](enumeratematches(in_options_range_using_)~a0ee78.md) for a description of the constant in context.
- [`withTransparentBounds`](matchingoptions/withtransparentbounds.md) — Specifies that matching may examine parts of the string beyond the bounds of the search range, for purposes such as word boundary detection, lookahead, etc. This constant has no effect if the search range contains the entire string. See ...
- [`withoutAnchoringBounds`](matchingoptions/withoutanchoringbounds.md) — Specifies that `^` and `$` will not automatically match the beginning and end of the search range, but will still match the beginning and end of the entire string. This constant has no effect if the search range contains the entire strin...

### Initializers

- [`init(rawValue:)`](matchingoptions/init(rawvalue_)~856649.md)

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
- [`NSRegularExpression.MatchingFlags`](matchingflags.md) — Set by the Block as the matching progresses, completes, or fails. Used by the method [`enumerateMatches(in:options:range:using:)`](enumeratematches(in_options_range_using_)~a0ee78.md).
