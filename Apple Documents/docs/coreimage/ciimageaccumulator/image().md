---
title: "image()"
path: /documentation/coreimage/ciimageaccumulator/image()
url: https://developer.apple.com/documentation/coreimage/ciimageaccumulator/image()
kind: method
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# image()

*Instance Method*

Returns the current contents of the image accumulator.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
func image() -> CIImage
```

## Return Value

The  image object that represents the current contents of the image accumulator.

## See Also

### Obtaining Data From an Image Accumulator

- [`extent`](extent.md) — The extent of the image associated with the image accumulator.
- [`format`](format.md) — The pixel format of the image accumulator.
