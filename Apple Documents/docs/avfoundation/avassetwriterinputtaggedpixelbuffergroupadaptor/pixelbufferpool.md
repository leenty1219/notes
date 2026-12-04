---
title: "pixelBufferPool"
path: /documentation/avfoundation/avassetwriterinputtaggedpixelbuffergroupadaptor/pixelbufferpool
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinputtaggedpixelbuffergroupadaptor/pixelbufferpool
kind: property
module: AVFoundation
platforms: "iOS 17.0+ (deprecated 27.0), iPadOS 17.0+ (deprecated 27.0), Mac Catalyst 17.0+ (deprecated 27.0), macOS 14.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# pixelBufferPool

*Instance Property*

A pixel buffer pool that vends and efficiently recycles the pixel buffers of tagged buffer groups.

**Availability:** iOS 17.0+ (deprecated 27.0), iPadOS 17.0+ (deprecated 27.0), Mac Catalyst 17.0+ (deprecated 27.0), macOS 14.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
var pixelBufferPool: CVPixelBufferPool? { get }
```

## Discussion

For maximum efficiency, create the pixel buffers of tagged buffer groups using this pool with the [`CVPixelBufferPoolCreatePixelBuffer(_:_:_:)`](../../corevideo/cvpixelbufferpoolcreatepixelbuffer(______)~af634f.md) function.

The value of this property is `nil` before you call [`startWriting()`](../avassetwriter/startwriting().md) on the associated [`AVAssetWriter`](../avassetwriter.md) object. Query this property after writing starts to retrieve a `non-nil` value.

This property is not key value observable.

## See Also

### Configuring the buffer pool

- [`sourcePixelBufferAttributes`](sourcepixelbufferattributes.md) — The attributes of buffers that the adaptor’s pixel buffer pool vends. *(deprecated)*
