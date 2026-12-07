---
title: "ByteCountFormatStyle.Units"
path: /documentation/foundation/bytecountformatstyle/units
url: https://developer.apple.com/documentation/foundation/bytecountformatstyle/units
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# ByteCountFormatStyle.Units

*Structure*

The units to use when formatting a byte count, such as kilobytes or gigabytes.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Units
```

## Topics

### Units

- [`default`](units/default.md) — A value that indicates a format style should use the most appropriate units to express a byte count.
- [`all`](units/all.md) — A value that allows the use of all byte-count units.
- [`bytes`](units/bytes.md) — A value that indicates a format style should express byte counts in individual bytes.
- [`kb`](units/kb.md) — The kilobytes unit.
- [`mb`](units/mb.md) — The megabytes unit.
- [`gb`](units/gb.md) — The gigabytes unit.
- [`tb`](units/tb.md) — The terabytes unit.
- [`pb`](units/pb.md) — The petabytes unit.
- [`eb`](units/eb.md) — The exabytes unit.
- [`zb`](units/zb.md) — The zettabytes unit.
- [`ybOrHigher`](units/yborhigher.md) — A value that indicates a format style should express byte counts as yottabytes or higher.

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Creating a byte count style

- [`init(style:allowedUnits:spellsOutZero:includesActualByteCount:locale:)`](init(style_allowedunits_spellsoutzero_includesactualbytecount_locale_)~4580ae.md) — Initializes a byte count format style.
