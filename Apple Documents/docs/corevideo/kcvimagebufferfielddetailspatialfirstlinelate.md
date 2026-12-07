---
title: "kCVImageBufferFieldDetailSpatialFirstLineLate"
path: /documentation/corevideo/kcvimagebufferfielddetailspatialfirstlinelate
url: https://developer.apple.com/documentation/corevideo/kcvimagebufferfielddetailspatialfirstlinelate
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCVImageBufferFieldDetailSpatialFirstLineLate

*Global Variable*

A key to the spatial first line late detail field of the image buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCVImageBufferFieldDetailSpatialFirstLineLate: CFString
```

## Discussion

The spatial first line early detail field value is of type [`CFString`](../corefoundation/cfstring.md). The image buffer contains interleaved fields. The first line of image data corresponds to the first bottom, even-numbered, field.

## See Also

### Constants

- [`kCVImageBufferFieldDetailTemporalTopFirst`](kcvimagebufferfielddetailtemporaltopfirst.md) — A key to the temporal top first detail field of the image buffer.
- [`kCVImageBufferFieldDetailTemporalBottomFirst`](kcvimagebufferfielddetailtemporalbottomfirst.md) — A key to the temporal bottom first detail field of the image buffer.
- [`kCVImageBufferFieldDetailSpatialFirstLineEarly`](kcvimagebufferfielddetailspatialfirstlineearly.md) — A key to the spatial first line early detail field of the image buffer.
