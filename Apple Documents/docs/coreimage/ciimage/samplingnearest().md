---
title: "samplingNearest()"
path: /documentation/coreimage/ciimage/samplingnearest()
url: https://developer.apple.com/documentation/coreimage/ciimage/samplingnearest()
kind: method
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# samplingNearest()

*Instance Method*

Create an image by changing the receiver’s sample mode to nearest neighbor.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
func samplingNearest() -> CIImage
```

## Return Value

 An autoreleased [`CIImage`](../ciimage.md) instance with a nearest sampling.

## See Also

### Sampling the Image

- [`samplingLinear()`](samplinglinear().md) — Create an image by changing the receiver’s sample mode to bilinear interpolation.
