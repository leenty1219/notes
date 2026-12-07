---
title: "AlignmentOptions"
path: /documentation/foundation/alignmentoptions
url: https://developer.apple.com/documentation/foundation/alignmentoptions
kind: struct
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# AlignmentOptions

*Structure*

Values representing alignment operations.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
struct AlignmentOptions
```

## Overview

These constants are used by the [`NSIntegralRectWithOptions(_:_:)`](nsintegralrectwithoptions(____)~e82be8.md) function and other related methods, such as [`backingAlignedRect(_:options:)`](../appkit/nsview/backingalignedrect(__options_)~ba2cae.md).

## Topics

### Constants

- [`alignMinXInward`](alignmentoptions/alignminxinward.md) — Specifies that alignment of the minimum X coordinate should be to the nearest inward integral value.
- [`alignMinYInward`](alignmentoptions/alignminyinward.md) — Specifies that alignment of the minimum Y coordinate should be to the nearest inward integral value.
- [`alignMaxXInward`](alignmentoptions/alignmaxxinward.md) — Specifies that alignment of the maximum X coordinate should be to the nearest inward integral value.
- [`alignMaxYInward`](alignmentoptions/alignmaxyinward.md) — Specifies that alignment of the maximum X coordinate should be to the nearest inward integral value.
- [`alignWidthInward`](alignmentoptions/alignwidthinward.md) — Specifies that alignment of the width should be to the nearest inward integral value.
- [`alignHeightInward`](alignmentoptions/alignheightinward.md) — Specifies that alignment of the height should be to the nearest inward integral value.
- [`alignMinXOutward`](alignmentoptions/alignminxoutward.md) — Specifies that alignment of the minimum X coordinate should be to the nearest outward integral value.
- [`alignMinYOutward`](alignmentoptions/alignminyoutward.md) — Specifies that alignment of the minimum Y coordinate should be to the nearest outward integral value.
- [`alignMaxXOutward`](alignmentoptions/alignmaxxoutward.md) — Specifies that alignment of the maximum X coordinate should be to the nearest outward integral value.
- [`alignMaxYOutward`](alignmentoptions/alignmaxyoutward.md) — Specifies that alignment of the maximum Y coordinate should be to the nearest outward integral value.
- [`alignWidthOutward`](alignmentoptions/alignwidthoutward.md) — Specifies that alignment of the width should be to the nearest outward integral value.
- [`alignHeightOutward`](alignmentoptions/alignheightoutward.md) — Specifies that alignment of the height should be to the nearest outward integral value.
- [`alignMinXNearest`](alignmentoptions/alignminxnearest.md) — Specifies that alignment of the minimum X coordinate should be to the nearest integral value.
- [`alignMinYNearest`](alignmentoptions/alignminynearest.md) — Specifies that alignment of the minimum Y coordinate should be to the nearest integral value.
- [`alignMaxXNearest`](alignmentoptions/alignmaxxnearest.md) — Specifies that alignment of the maximum X coordinate should be to the nearest integral value.
- [`alignMaxYNearest`](alignmentoptions/alignmaxynearest.md) — Specifies that alignment of the maximum Y coordinate should be to the nearest integral value.
- [`alignWidthNearest`](alignmentoptions/alignwidthnearest.md) — Specifies that alignment of the width should be to the nearest integral value.
- [`alignHeightNearest`](alignmentoptions/alignheightnearest.md) — Specifies that alignment of the height should be to the nearest integral value.
- [`alignRectFlipped`](alignmentoptions/alignrectflipped.md) — This option should be included  if the rectangle is in a flipped coordinate system. This allows 0.5 to be treated in a visually consistent way.
- [`alignAllEdgesInward`](alignmentoptions/alignalledgesinward.md) — Aligns all edges inward. This is the same as `NSAlignMinXInward|NSAlignMaxXInward|NSAlignMinYInward|NSAlignMaxYInward`.
- [`alignAllEdgesOutward`](alignmentoptions/alignalledgesoutward.md) — Aligns all edges outwards. This is the same as `NSAlignMinXOutward|NSAlignMaxXOutward|NSAlignMinYOutward|NSAlignMaxYOutward`.
- [`alignAllEdgesNearest`](alignmentoptions/alignalledgesnearest.md) — Aligns all edges to the nearest value. This is the same as `NSAlignMinXNearest|NSAlignMaxXNearest|NSAlignMinYNearest|NSAlignMaxYNearest`.

### Initializers

- [`init(rawValue:)`](alignmentoptions/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Related Types

- [`NSRectEdge`](nsrectedge.md)
- [`NSRectArray`](nsrectarray.md) — Type indicating a parameter is array of `NSRect` structures.
- [`NSRectPointer`](nsrectpointer.md) — Type indicating a parameter is a pointer to an `NSRect` structure.
