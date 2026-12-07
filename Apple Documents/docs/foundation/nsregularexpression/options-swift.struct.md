---
title: "NSRegularExpression.Options"
path: /documentation/foundation/nsregularexpression/options-swift.struct
url: https://developer.apple.com/documentation/foundation/nsregularexpression/options-swift.struct
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSRegularExpression.Options

*Structure*

These constants define the regular expression options. These constants are used by the property [`options`](options-swift.property.md), [`regularExpressionWithPattern:options:error:`](regularexpressionwithpattern_options_error_~96c014.md), and [`init(pattern:options:)`](init(pattern_options_)~cf0cda.md).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Options
```

## Topics

### Constants

- [`caseInsensitive`](options-swift.struct/caseinsensitive.md) — Match letters in the pattern independent of case.
- [`allowCommentsAndWhitespace`](options-swift.struct/allowcommentsandwhitespace.md) — Ignore whitespace and #-prefixed comments in the pattern.
- [`ignoreMetacharacters`](options-swift.struct/ignoremetacharacters.md) — Treat the entire pattern as a literal string.
- [`dotMatchesLineSeparators`](options-swift.struct/dotmatcheslineseparators.md) — Allow `.` to match any character, including line separators.
- [`anchorsMatchLines`](options-swift.struct/anchorsmatchlines.md) — Allow `^` and `$` to match the start and end of lines.
- [`useUnixLineSeparators`](options-swift.struct/useunixlineseparators.md) — Treat only `\n` as a line separator (otherwise, all standard line separators are used).
- [`useUnicodeWordBoundaries`](options-swift.struct/useunicodewordboundaries.md) — Use Unicode `TR#29` to specify word boundaries (otherwise, traditional regular expression word boundaries are used).

### Initializers

- [`init(rawValue:)`](options-swift.struct/init(rawvalue_)~856649.md)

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

- [`NSRegularExpression.MatchingFlags`](matchingflags.md) — Set by the Block as the matching progresses, completes, or fails. Used by the method [`enumerateMatches(in:options:range:using:)`](enumeratematches(in_options_range_using_)~a0ee78.md).
- [`NSRegularExpression.MatchingOptions`](matchingoptions.md) — The matching options constants specify the reporting, completion and matching rules to the expression matching methods. These constants are used by all methods that search for, or replace values, using a regular expression.
