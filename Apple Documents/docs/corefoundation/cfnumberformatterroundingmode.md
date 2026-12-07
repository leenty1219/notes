---
title: "CFNumberFormatterRoundingMode"
path: /documentation/corefoundation/cfnumberformatterroundingmode
url: https://developer.apple.com/documentation/corefoundation/cfnumberformatterroundingmode
kind: enum
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberFormatterRoundingMode

*Enumeration*

These constants are used to specify how numbers should be rounded.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CFNumberFormatterRoundingMode
```

## Topics

### Constants

- [`CFNumberFormatterRoundingMode.roundCeiling`](cfnumberformatterroundingmode/roundceiling.md) — Round towards positive infinity.
- [`CFNumberFormatterRoundingMode.roundFloor`](cfnumberformatterroundingmode/roundfloor.md) — Round towards negative infinity.
- [`CFNumberFormatterRoundingMode.roundDown`](cfnumberformatterroundingmode/rounddown.md) — Round towards zero.
- [`CFNumberFormatterRoundingMode.roundUp`](cfnumberformatterroundingmode/roundup.md) — Round away from zero.
- [`CFNumberFormatterRoundingMode.roundHalfEven`](cfnumberformatterroundingmode/roundhalfeven.md) — Round towards the nearest integer, or towards an even number if equidistant.
- [`CFNumberFormatterRoundingMode.roundHalfDown`](cfnumberformatterroundingmode/roundhalfdown.md) — Round towards the nearest integer, or towards zero if equidistant.
- [`CFNumberFormatterRoundingMode.roundHalfUp`](cfnumberformatterroundingmode/roundhalfup.md) — Round towards the nearest integer, or away from zero if equidistant.

### Initializers

- [`init(rawValue:)`](cfnumberformatterroundingmode/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [Number Formatter Styles](number-formatter-styles.md) — Predefined number format styles.
- [Number Formatter Property Keys](number-formatter-property-keys.md) — The keys used in key-value pairs to specify the value of number formatter properties.
- [Number Format Options](number_format_options.md) — These constants are used to specify how numbers should be parsed.
- [Padding Positions](padding-positions.md) — These constants are used to specify how numbers should be padded.
