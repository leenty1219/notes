---
title: "maskImage"
path: /documentation/coreimage/ciblendwithmask/maskimage
url: https://developer.apple.com/documentation/coreimage/ciblendwithmask/maskimage
kind: property
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# maskImage

*Instance Property*

A grayscale mask that defines the blend.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
var maskImage: CIImage? { get set }
```

## Discussion

When a mask value is 0.0, the result is the background. When the mask value is 1.0, the result is the image.

## See Also

### Instance Properties

- [`backgroundImage`](backgroundimage.md) — The image to use as a background image.
- [`inputImage`](inputimage.md) — The image to use as a foreground image.
