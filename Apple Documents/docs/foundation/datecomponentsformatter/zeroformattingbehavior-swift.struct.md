---
title: "DateComponentsFormatter.ZeroFormattingBehavior"
path: /documentation/foundation/datecomponentsformatter/zeroformattingbehavior-swift.struct
url: https://developer.apple.com/documentation/foundation/datecomponentsformatter/zeroformattingbehavior-swift.struct
kind: struct
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# DateComponentsFormatter.ZeroFormattingBehavior

*Structure*

Formatting constants for when values contain zeroes.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct ZeroFormattingBehavior
```

## Topics

### Constants

- [`default`](zeroformattingbehavior-swift.struct/default.md) — The default formatting behavior. When using positional units, this behavior drops leading zeroes but pads middle and trailing values with zeros as needed. For example, with hours, minutes, and seconds displayed, the value for one hour an...
- [`dropLeading`](zeroformattingbehavior-swift.struct/dropleading.md) — The drop leading zeroes formatting behavior. Units whose values are 0 are dropped starting at the beginning of the sequence. Units continue to be dropped until a non-zero value is encountered. For example, when days, hours, minutes, and ...
- [`dropMiddle`](zeroformattingbehavior-swift.struct/dropmiddle.md) — The drop middle zero units behavior. Units whose values are 0 are dropped from anywhere in the middle of a sequence. For example, when days, hours, minutes, and seconds are allowed, the abbreviated version of one hour, zero minutes, and ...
- [`dropTrailing`](zeroformattingbehavior-swift.struct/droptrailing.md) — The drop trailing zero units behavior. Units whose value is 0 are dropped starting at the end of the sequence. For example, when days, hours, minutes, and seconds are allowed, the abbreviated version of one hour is displayed as “0d 1h”.
- [`dropAll`](zeroformattingbehavior-swift.struct/dropall.md) — The drop all zero units behavior. This behavior drops all units whose values are 0. For example, when days, hours, minutes, and seconds are allowed, the abbreviated version of one hour is displayed as “1h”.
- [`pad`](zeroformattingbehavior-swift.struct/pad.md) — The add padding zeroes behavior. This behavior pads values with zeroes as appropriate. For example, consider the value of one hour formatted using the positional and abbreviated unit styles. When days, hours, minutes, and seconds are all...

### Initializers

- [`init(rawValue:)`](zeroformattingbehavior-swift.struct/init(rawvalue_)~856649.md)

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

- [`DateComponentsFormatter.UnitsStyle`](unitsstyle-swift.enum.md) — Constants for specifying how to represent quantities of time.
