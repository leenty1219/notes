---
title: "locale"
path: /documentation/foundation/bytecountformatstyle/locale
url: https://developer.apple.com/documentation/foundation/bytecountformatstyle/locale
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# locale

*Instance Property*

The locale to use to format the numeric part of the byte count.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var locale: Locale { get set }
```

## Discussion

To change the format style’s locale, use [`locale(_:)`](../formatstyle/locale(__)~845ef4.md).

## See Also

### Accessing style properties

- [`allowedUnits`](allowedunits.md) — The units the format style can use to express the byte count.
- [`ByteCountFormatStyle.Units`](units.md) — The units to use when formatting a byte count, such as kilobytes or gigabytes.
- [`spellsOutZero`](spellsoutzero.md) — A Boolean value that indicates whether the format style should spell out zero-byte values as text.
- [`includesActualByteCount`](includesactualbytecount.md) — A Boolean value that indicates whether the format style should include the exact byte count, in addition to expressing it in terms of units.
