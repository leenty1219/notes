---
title: "allowedUnits"
path: /documentation/foundation/bytecountformatstyle/allowedunits
url: https://developer.apple.com/documentation/foundation/bytecountformatstyle/allowedunits
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# allowedUnits

*Instance Property*

The units the format style can use to express the byte count.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var allowedUnits: ByteCountFormatStyle.Units { get set }
```

## See Also

### Accessing style properties

- [`ByteCountFormatStyle.Units`](units.md) — The units to use when formatting a byte count, such as kilobytes or gigabytes.
- [`spellsOutZero`](spellsoutzero.md) — A Boolean value that indicates whether the format style should spell out zero-byte values as text.
- [`includesActualByteCount`](includesactualbytecount.md) — A Boolean value that indicates whether the format style should include the exact byte count, in addition to expressing it in terms of units.
- [`locale`](locale.md) — The locale to use to format the numeric part of the byte count.
