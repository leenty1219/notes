---
title: "sourceImage"
path: /documentation/avfoundation/avasynchronousciimagefilteringrequest/sourceimage
url: https://developer.apple.com/documentation/avfoundation/avasynchronousciimagefilteringrequest/sourceimage
kind: property
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.11+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# sourceImage

*Instance Property*

The current video frame image.

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.11+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
var sourceImage: CIImage { get }
```

## Discussion

To apply a Core Image filter to this image, assign it to the `inputImage` parameter of a [`CIFilter`](../../coreimage/cifilter-swift.class.md) object, or use a [`CIImage`](../../coreimage/ciimage.md) convenience method such as the [`applyingFilter(_:parameters:)`](../../coreimage/ciimage/applyingfilter(__parameters_)~9a6447.md) method.

The pixel format for this image is the [`BGRA8`](../../coreimage/ciformat/bgra8.md) format (of the [`kCVPixelFormatType_32BGRA`](../../corevideo/kcvpixelformattype_32bgra.md) type). Unlike when processing video with the [`AVAsynchronousVideoCompositionRequest`](../avasynchronousvideocompositionrequest.md) class, the [`renderContext`](../avasynchronousvideocompositionrequest/rendercontext.md) object’s [`renderTransform`](../avvideocompositionrendercontext/rendertransform.md) property is already applied to this image.
