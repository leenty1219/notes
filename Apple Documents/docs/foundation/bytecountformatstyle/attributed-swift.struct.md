---
title: "ByteCountFormatStyle.Attributed"
path: /documentation/foundation/bytecountformatstyle/attributed-swift.struct
url: https://developer.apple.com/documentation/foundation/bytecountformatstyle/attributed-swift.struct
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# ByteCountFormatStyle.Attributed

*Structure*

A format style that converts byte counts into attributed strings.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Attributed
```

## Overview

Use the [`attributed`](attributed-swift.property.md) modifier on a [`ByteCountFormatStyle`](../bytecountformatstyle.md) to create a format style of this type.

The attributed strings that this fomat style creates contain attributes from the [`AttributeScopes.FoundationAttributes.NumberFormatAttributes`](../attributescopes/foundationattributes/numberformatattributes.md) attribute scope. Use these attributes to determine which runs of the attributed string represent different parts of the formatted value.

## Topics

### Formatting a byte count

- [`format(_:)`](attributed-swift.struct/format(__)~201f7f.md) — Formats a numeric byte count, using this style.

### Customizing style behavior

- [`style`](attributed-swift.struct/style.md) — The semantic style the format style uses to represent a byte count value.
- [`ByteCountFormatStyle.Style`](style-swift.enum.md) — The semantic style to use when formatting a byte count value.

### Accessing style properties

- [`allowedUnits`](attributed-swift.struct/allowedunits.md) — The units the format style can use to express the byte count.
- [`spellsOutZero`](attributed-swift.struct/spellsoutzero.md) — A Boolean value that indicates whether the format style should spell out zero-byte values as text.
- [`includesActualByteCount`](attributed-swift.struct/includesactualbytecount.md) — A Boolean value that indicates whether the format style should include the exact byte count, in addition to expressing it in terms of units.
- [`locale`](attributed-swift.struct/locale.md) — The locale to use to format the numeric part of the byte count.

### Modifying style locale

- [`locale(_:)`](attributed-swift.struct/locale(__)~845ef4.md) — Modifies the format style to use the specified locale.

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`FormatStyle`](../formatstyle.md) — A type that converts a given data type into a representation in another type, such as a string.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating attributed strings

- [`attributed`](attributed-swift.property.md) — An attributed format style based on the byte count format style.
