---
title: "applyCleanAperture"
path: /documentation/coreimage/ciimageoption/applycleanaperture
url: https://developer.apple.com/documentation/coreimage/ciimageoption/applycleanaperture
kind: property
module: Core Image
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# applyCleanAperture

*Type Property*

A Boolean value to control whether an image created with a CVPixelBuffer or an IOSurface should be cropped and offset according clean aperture attachments.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
static let applyCleanAperture: CIImageOption
```

## Discussion

For a `CVPixelBuffer` this will use `kCVImageBufferPreferredCleanApertureKey` or `kCVImageBufferCleanApertureKey`.

If the value for this option is:

- True: then image will be cropped and offset to the clean aperture.
- False: then the full image is returned.
- [`CIVector`](../civector.md) : then use it as a `CGRect` to crop and offset.
- Not specified : then it will behave as if False was specified.
