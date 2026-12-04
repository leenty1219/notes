---
title: "format"
path: /documentation/coreimage/ciimageprocessorinput/format
url: https://developer.apple.com/documentation/coreimage/ciimageprocessorinput/format
kind: property
module: Core Image
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# format

*Instance Property*

The pixel format of the CPU memory that your Core Image Processor Kernel can read pixels from.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
var format: CIFormat { get }
```

## See Also

### Getting Supplemental Information for Image Processing

- [`region`](region.md) — The rectangular region of the input image that your Core Image Processor Kernel can use to provide the output.
- [`bytesPerRow`](bytesperrow.md) — The bytes per row of the CPU memory that your Core Image Processor Kernel can read pixelsfrom.
