---
title: "ISO8601DateFormatter.Options"
path: /documentation/foundation/iso8601dateformatter/options
url: https://developer.apple.com/documentation/foundation/iso8601dateformatter/options
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# ISO8601DateFormatter.Options

*Structure*

Options used to generate and parse ISO 8601 date representations.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Options
```

## Topics

### Constants

- [`withYear`](options/withyear.md)
- [`withMonth`](options/withmonth.md)
- [`withWeekOfYear`](options/withweekofyear.md)
- [`withDay`](options/withday.md)
- [`withTime`](options/withtime.md)
- [`withTimeZone`](options/withtimezone.md)
- [`withSpaceBetweenDateAndTime`](options/withspacebetweendateandtime.md)
- [`withDashSeparatorInDate`](options/withdashseparatorindate.md)
- [`withColonSeparatorInTime`](options/withcolonseparatorintime.md)
- [`withColonSeparatorInTimeZone`](options/withcolonseparatorintimezone.md)
- [`withFullDate`](options/withfulldate.md)
- [`withFullTime`](options/withfulltime.md)
- [`withInternetDateTime`](options/withinternetdatetime.md)

### Initializers

- [`init(rawValue:)`](options/init(rawvalue_)~856649.md)

### Type Properties

- [`withFractionalSeconds`](options/withfractionalseconds.md) — The date representation uses the colon separator (`:`) in the time zone.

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
