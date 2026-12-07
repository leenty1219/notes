---
title: "kCVImageBufferFieldDetailSpatialFirstLineEarly"
path: /documentation/corevideo/kcvimagebufferfielddetailspatialfirstlineearly
url: https://developer.apple.com/documentation/corevideo/kcvimagebufferfielddetailspatialfirstlineearly
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCVImageBufferFieldDetailSpatialFirstLineEarly

*Global Variable*

A key to the spatial first line early detail field of the image buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCVImageBufferFieldDetailSpatialFirstLineEarly: CFString
```

## Discussion

The spatial first line early detail field value is of type [`CFString`](../corefoundation/cfstring.md). The image buffer contains interleaved fields. The first line of image data corresponds to the first top, odd-numbered, field.

## See Also

### Constants

- [`kCVImageBufferFieldDetailTemporalTopFirst`](kcvimagebufferfielddetailtemporaltopfirst.md) — A key to the temporal top first detail field of the image buffer.
- [`kCVImageBufferFieldDetailTemporalBottomFirst`](kcvimagebufferfielddetailtemporalbottomfirst.md) — A key to the temporal bottom first detail field of the image buffer.
- [`kCVImageBufferFieldDetailSpatialFirstLineLate`](kcvimagebufferfielddetailspatialfirstlinelate.md) — A key to the spatial first line late detail field of the image buffer.
