---
title: "samplingLinear()"
path: /documentation/coreimage/ciimage/samplinglinear()
url: https://developer.apple.com/documentation/coreimage/ciimage/samplinglinear()
kind: method
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# samplingLinear()

*Instance Method*

Create an image by changing the receiver’s sample mode to bilinear interpolation.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
func samplingLinear() -> CIImage
```

## Return Value

 An autoreleased [`CIImage`](../ciimage.md) instance with a bilinear sampling.

## See Also

### Sampling the Image

- [`samplingNearest()`](samplingnearest().md) — Create an image by changing the receiver’s sample mode to nearest neighbor.
