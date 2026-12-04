---
title: "AVCaptionUnitsType"
path: /documentation/avfoundation/avcaptionunitstype
url: https://developer.apple.com/documentation/avfoundation/avcaptionunitstype
kind: enum
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS"
---

# AVCaptionUnitsType

*Enumeration*

A structure that defines a units for caption formats.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS

```swift
enum AVCaptionUnitsType
```

## Overview

Some geometry values may use sizing and positioning with different units. In some cases, an object might allow multiple kinds of dimensions varying by units.

## Topics

### Unit types

- [`AVCaptionUnitsType.cells`](avcaptionunitstype/cells.md) — A cell-based unit type.
- [`AVCaptionUnitsType.percent`](avcaptionunitstype/percent.md) — A percentage-based unit type.
- [`AVCaptionUnitsType.unspecified`](avcaptionunitstype/unspecified.md) — An unspecified unit type.

### Initializers

- [`init(rawValue:)`](avcaptionunitstype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting the dimensions

- [`value`](avcaptiondimension/value.md) — The value of the coordinate or length.
- [`units`](avcaptiondimension/units.md) — The units of the coordinate, such as cells or points.
