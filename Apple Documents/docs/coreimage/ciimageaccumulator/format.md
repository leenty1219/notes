---
title: "format"
path: /documentation/coreimage/ciimageaccumulator/format
url: https://developer.apple.com/documentation/coreimage/ciimageaccumulator/format
kind: property
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# format

*Instance Property*

The pixel format of the image accumulator.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
var format: CIFormat { get }
```

## Discussion

For applicable values, see Pixel Formats.

## See Also

### Obtaining Data From an Image Accumulator

- [`extent`](extent.md) — The extent of the image associated with the image accumulator.
- [`image()`](image().md) — Returns the current contents of the image accumulator.
