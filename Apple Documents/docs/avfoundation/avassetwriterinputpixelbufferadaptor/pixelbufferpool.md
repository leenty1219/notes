---
title: "pixelBufferPool"
path: /documentation/avfoundation/avassetwriterinputpixelbufferadaptor/pixelbufferpool
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinputpixelbufferadaptor/pixelbufferpool
kind: property
module: AVFoundation
platforms: "iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# pixelBufferPool

*Instance Property*

A pool of pixel buffers to append to the adaptor’s input.

**Availability:** iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
var pixelBufferPool: CVPixelBufferPool? { get }
```

## Discussion

For maximum efficiency, you should create [CVPixelBuffer](../../corevideo/cvpixelbuffer-q2e.md) objects for [`append(_:withPresentationTime:)`](append(__withpresentationtime_)~fe6132.md) by using this pool with the [`CVPixelBufferPoolCreatePixelBuffer(_:_:_:)`](../../corevideo/cvpixelbufferpoolcreatepixelbuffer(______)~af634f.md) function.

This value is `nil` prior to calling [`startSession(atSourceTime:)`](../avassetwriter/startsession(atsourcetime_)~671ab2.md)on the associated [`AVAssetWriter`](../avassetwriter.md) object.

This property is key-value observable.

## See Also

### Accessing the pool

- [`sourcePixelBufferAttributes`](sourcepixelbufferattributes.md) — The attributes of the pixel buffers that the pool contains. *(deprecated)*
