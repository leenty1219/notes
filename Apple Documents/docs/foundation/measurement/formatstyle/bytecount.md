---
title: "Measurement.FormatStyle.ByteCount"
path: /documentation/foundation/measurement/formatstyle/bytecount
url: https://developer.apple.com/documentation/foundation/measurement/formatstyle/bytecount
kind: struct
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# Measurement.FormatStyle.ByteCount

*Structure*

A format style that provides string representations of byte counts, expressed as measurements of information storage.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct ByteCount
```

## Overview

Use this style with a [`Measurement`](../../measurement.md) whose unit type is [`UnitInformationStorage`](../../unitinformationstorage.md) to format byte counts according to locale conventions.

The following example creates a measurement of 1,024 bytes, and then formats it as an expression of memory storage, with the default byte count format style:

```swift
let count = Measurement(value: 1024, unit: UnitInformationStorage.bytes)
let formatted = count.formatted(.byteCount(style: .memory)) // "1 kB"
```

You can also customize a byte count format style, and use this to format one or more [`Measurement`](../../measurement.md) instances. The following example creates a format style to only use kilobyte units, and to spell out the exact byte count of the measurement.

```swift
let count = Measurement(value: 1024, unit: UnitInformationStorage.bytes)
let style = Measurement.FormatStyle.ByteCount(style: .memory,
                                              allowedUnits: .kb,
                                              spellsOutZero: true,
                                              includesActualByteCount: true,
                                              locale: Locale(identifier: "en_US"))
let customFormatted = style.format(count) // "1 kB (1,024 bytes)"
```

## Topics

### Creating a byte count style

- [`init(style:allowedUnits:spellsOutZero:includesActualByteCount:locale:)`](bytecount/init(style_allowedunits_spellsoutzero_includesactualbytecount_locale_)~4580ae.md) — Initializes a byte count format style.

### Formatting byte count measurements

- [`format(_:)`](bytecount/format(__)~201f7f.md) — Formats a byte count measurment, using this style.

### Accessing style properties

- [`allowedUnits`](bytecount/allowedunits.md) — The units the format style can use to express the byte count.
- [`Measurement.FormatStyle.ByteCount.Units`](bytecount/units.md) — The type the measurement format style uses to represent byte-counting units.
- [`spellsOutZero`](bytecount/spellsoutzero.md) — A Boolean value that indicates whether the format style should spell out zero-byte values as text.
- [`includesActualByteCount`](bytecount/includesactualbytecount.md) — A Boolean value that indicates whether the format style should include the exact byte count, in addition to expressing it in terms of units.
- [`style`](bytecount/style-swift.property.md) — The style of byte count to express, such as memory or file system storage.
- [`Measurement.FormatStyle.ByteCount.Style`](bytecount/style-swift.typealias.md) — The type used to represent the style of the formatted byte count.
- [`locale`](bytecount/locale.md) — The locale to use to format the numeric part of the byte count.

### Modifying style locale

- [`locale(_:)`](bytecount/locale(__)~845ef4.md) — Modifies the format style to use the specified locale.

### Creating attributed strings

- [`attributed`](bytecount/attributed.md) — An attributed format style based on the byte count format style.
- [`Measurement.AttributedStyle.ByteCount`](../attributedstyle/bytecount.md) — A format style that converts byte counts into attributed strings.

## Relationships

### Conforms To

- [`Decodable`](../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`FormatStyle`](../../formatstyle.md) — A type that converts a given data type into a representation in another type, such as a string.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Applying byte-count styles

- [`byteCount(style:allowedUnits:spellsOutZero:includesActualByteCount:)`](../../formatstyle/bytecount(style_allowedunits_spellsoutzero_includesactualbytecount_)-59ep0~0c6da9.md) — Returns a format style to format a data storage value.
- [`ByteCountFormatStyle`](../../bytecountformatstyle.md) — A format style that provides string representations of byte counts.
- [`byteCount(style:allowedUnits:spellsOutZero:includesActualByteCount:)`](../../formatstyle/bytecount(style_allowedunits_spellsoutzero_includesactualbytecount_)-ev0u~839c07.md) — Returns a format style to format a data storage value represented with Foundation’s measurement type.
