---
title: "ByteCountFormatStyle"
path: /documentation/foundation/bytecountformatstyle
url: https://developer.apple.com/documentation/foundation/bytecountformatstyle
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# ByteCountFormatStyle

*Structure*

A format style that provides string representations of byte counts.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct ByteCountFormatStyle
```

## Overview

The following example creates an `Int` representing 1,024 bytes, and then formats it as an expression of memory storage, with the default byte count format style.

```swift
let count: Int64 = 1024
let formatted = count.formatted(.byteCount(style: .memory)) // "1 kB"
```

You can also customize a byte count format style, and use this to format one or more [`Int64`](../swift/int64.md) instances. The following example creates a format style to only use kilobyte units, and to spell out the exact byte count of the measurement.

```swift
let style = ByteCountFormatStyle(style: .memory,                                 
                                 allowedUnits: [.kb],
                                 spellsOutZero: true,
                                 includesActualByteCount: false,
                                 locale: Locale(identifier: "en_US"))
let counts: [Int64] = [0, 1024, 2048, 4096, 8192, 16384, 32768, 65536]
let formatted = counts.map ( {style.format($0) } ) // ["Zero kB", "1 kB", "2 kB", "4 kB", "8 kB", "16 kB", "32 kB", "64 kB"]
```

## Topics

### Creating a byte count style

- [`init(style:allowedUnits:spellsOutZero:includesActualByteCount:locale:)`](bytecountformatstyle/init(style_allowedunits_spellsoutzero_includesactualbytecount_locale_)~4580ae.md) — Initializes a byte count format style.
- [`ByteCountFormatStyle.Units`](bytecountformatstyle/units.md) — The units to use when formatting a byte count, such as kilobytes or gigabytes.

### Formatting byte count values

- [`format(_:)`](bytecountformatstyle/format(__)~201f7f.md) — Formats a numeric byte count, using this style.

### Customizing style behavior

- [`style`](bytecountformatstyle/style-swift.property.md) — The semantic style the format style uses to represent a byte count value.
- [`ByteCountFormatStyle.Style`](bytecountformatstyle/style-swift.enum.md) — The semantic style to use when formatting a byte count value.

### Accessing style properties

- [`allowedUnits`](bytecountformatstyle/allowedunits.md) — The units the format style can use to express the byte count.
- [`ByteCountFormatStyle.Units`](bytecountformatstyle/units.md) — The units to use when formatting a byte count, such as kilobytes or gigabytes.
- [`spellsOutZero`](bytecountformatstyle/spellsoutzero.md) — A Boolean value that indicates whether the format style should spell out zero-byte values as text.
- [`includesActualByteCount`](bytecountformatstyle/includesactualbytecount.md) — A Boolean value that indicates whether the format style should include the exact byte count, in addition to expressing it in terms of units.
- [`locale`](bytecountformatstyle/locale.md) — The locale to use to format the numeric part of the byte count.

### Modifying style locale

- [`locale(_:)`](bytecountformatstyle/locale(__)~845ef4.md) — Modifies the format style to use the specified locale.

### Creating attributed strings

- [`attributed`](bytecountformatstyle/attributed-swift.property.md) — An attributed format style based on the byte count format style.
- [`ByteCountFormatStyle.Attributed`](bytecountformatstyle/attributed-swift.struct.md) — A format style that converts byte counts into attributed strings.

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`FormatStyle`](formatstyle.md) — A type that converts a given data type into a representation in another type, such as a string.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Applying byte-count styles

- [`byteCount(style:allowedUnits:spellsOutZero:includesActualByteCount:)`](formatstyle/bytecount(style_allowedunits_spellsoutzero_includesactualbytecount_)-59ep0~0c6da9.md) — Returns a format style to format a data storage value.
- [`byteCount(style:allowedUnits:spellsOutZero:includesActualByteCount:)`](formatstyle/bytecount(style_allowedunits_spellsoutzero_includesactualbytecount_)-ev0u~839c07.md) — Returns a format style to format a data storage value represented with Foundation’s measurement type.
- [`Measurement.FormatStyle.ByteCount`](measurement/formatstyle/bytecount.md) — A format style that provides string representations of byte counts, expressed as measurements of information storage.
