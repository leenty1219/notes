---
title: "spellsOutZero"
path: /documentation/foundation/measurement/attributedstyle/bytecount/spellsoutzero
url: https://developer.apple.com/documentation/foundation/measurement/attributedstyle/bytecount/spellsoutzero
kind: property
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# spellsOutZero

*Instance Property*

A Boolean value that indicates whether the format style should spell out zero-byte values as text.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var spellsOutZero: Bool { get set }
```

## Discussion

When this value is true, the format style produces output like `Zero kB`.

## See Also

### Accessing style properties

- [`allowedUnits`](allowedunits.md) — The units the format style can use to express the byte count.
- [`Measurement.AttributedStyle.ByteCount.Units`](units.md) — The type the measurement format style uses to represent byte-counting units.
- [`includesActualByteCount`](includesactualbytecount.md) — A Boolean value that indicates whether the format style should include the exact byte count, in addition to expressing it in terms of units.
- [`style`](style-swift.property.md) — The style of byte count to express, such as memory or file system storage.
- [`Measurement.AttributedStyle.ByteCount.Style`](style-swift.typealias.md) — The type used to represent the style of the formatted byte count.
- [`locale`](locale.md) — The locale to use to format the numeric part of the byte count.
