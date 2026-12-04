---
title: "Measurement.FormatStyle.UnitWidth"
path: /documentation/foundation/measurement/formatstyle/unitwidth
url: https://developer.apple.com/documentation/foundation/measurement/formatstyle/unitwidth
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Measurement.FormatStyle.UnitWidth

*Structure*

Specifies the width of the unit, determining the textual representation.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct UnitWidth
```

## Topics

### Unit widths

- [`wide`](unitwidth/wide.md) — A unit width that shows the full unit name.
- [`abbreviated`](unitwidth/abbreviated.md) — An abbreviated unit width.
- [`narrow`](unitwidth/narrow.md) — The shortest unit width.

## Relationships

### Conforms To

- [`Decodable`](../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Modifying a measurement format style

- [`width`](width.md) — The width of the measurement unit.
- [`numberFormatStyle`](numberformatstyle.md) — The formatting of the measurement value.
- [`usage`](usage.md) — The intended purpose of the formatted measurement.
- [`hidesScaleName`](hidesscalename.md) — The visibility of the unit name of a temperature.
- [`locale`](locale.md) — The locale of the format style.
- [`locale(_:)`](locale(__)~845ef4.md) — Modifies the measurement format style to use the specified locale.
