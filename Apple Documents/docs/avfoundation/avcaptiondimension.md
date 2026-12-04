---
title: "AVCaptionDimension"
path: /documentation/avfoundation/avcaptiondimension
url: https://developer.apple.com/documentation/avfoundation/avcaptiondimension
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS"
---

# AVCaptionDimension

*Structure*

A structure that defines a caption dimension.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS

```swift
struct AVCaptionDimension
```

## Topics

### Inspecting the dimensions

- [`value`](avcaptiondimension/value.md) — The value of the coordinate or length.
- [`units`](avcaptiondimension/units.md) — The units of the coordinate, such as cells or points.
- [`AVCaptionUnitsType`](avcaptionunitstype.md) — A structure that defines a units for caption formats.

### Initializers

- [`init()`](avcaptiondimension/init().md) — Creates a caption dimension.
- [`init(value:units:)`](avcaptiondimension/init(value_units_)~e2b21e.md) — Creates a caption dimension with a value and unit type.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
