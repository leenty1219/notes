---
title: "kCVImageBufferFieldDetailTemporalTopFirst"
path: /documentation/corevideo/kcvimagebufferfielddetailtemporaltopfirst
url: https://developer.apple.com/documentation/corevideo/kcvimagebufferfielddetailtemporaltopfirst
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCVImageBufferFieldDetailTemporalTopFirst

*Global Variable*

A key to the temporal top first detail field of the image buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCVImageBufferFieldDetailTemporalTopFirst: CFString
```

## Discussion

The temporal top first detail field value is of type [`CFString`](../corefoundation/cfstring.md). The image buffer contains complete fields in alternating order. The top, odd-numbered, fields contain image data captured at an earlier time than bottom, even-numbered, fields.

## See Also

### Constants

- [`kCVImageBufferFieldDetailTemporalBottomFirst`](kcvimagebufferfielddetailtemporalbottomfirst.md) — A key to the temporal bottom first detail field of the image buffer.
- [`kCVImageBufferFieldDetailSpatialFirstLineEarly`](kcvimagebufferfielddetailspatialfirstlineearly.md) — A key to the spatial first line early detail field of the image buffer.
- [`kCVImageBufferFieldDetailSpatialFirstLineLate`](kcvimagebufferfielddetailspatialfirstlinelate.md) — A key to the spatial first line late detail field of the image buffer.
