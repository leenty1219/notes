---
title: "CVPixelBufferReleasePlanarBytesCallback"
path: /documentation/corevideo/cvpixelbufferreleaseplanarbytescallback
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferreleaseplanarbytescallback
kind: typealias
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CVPixelBufferReleasePlanarBytesCallback

*Type Alias*

Defines a pointer to a pixel buffer release callback function, which is called when a pixel buffer created by [`CVPixelBufferCreateWithPlanarBytes(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](cvpixelbuffercreatewithplanarbytes(______________________________)~8e9a6a.md) is released.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
typealias CVPixelBufferReleasePlanarBytesCallback = (UnsafeMutableRawPointer?, UnsafeRawPointer?, Int, Int, UnsafeMutablePointer<UnsafeRawPointer?>?) -> Void
```

## Parameters

- `releaseRefCon`: A pointer to application-defined data. This pointer is the same as that passed in the `releaseRefCon` parameter of [`CVPixelBufferCreateWithPlanarBytes(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](cvpixelbuffercreatewithplanarbytes(______________________________)~8e9a6a.md).
- `dataPtr`: A pointer to a plane descriptor block. This is the same pointer you passed to [`CVPixelBufferCreateWithPlanarBytes(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](cvpixelbuffercreatewithplanarbytes(______________________________)~8e9a6a.md) in the `dataPtr` parameter.
- `dataSize`: The size value you passed to [`CVPixelBufferCreateWithPlanarBytes(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](cvpixelbuffercreatewithplanarbytes(______________________________)~8e9a6a.md) in the `dataSize` parameter.
- `numberOfPlanes`: The number of planes value you passed to [`CVPixelBufferCreateWithPlanarBytes(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](cvpixelbuffercreatewithplanarbytes(______________________________)~8e9a6a.md) in the `numberOfPlanes` parameter.
- `planeAddresses`: A pointer to the base plane address you passed to [`CVPixelBufferCreateWithPlanarBytes(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](cvpixelbuffercreatewithplanarbytes(______________________________)~8e9a6a.md) in the `basePlaneAddress` parameter.

## Discussion

You use this callback to release the pixel data and perform any other cleanup when the system releases the pixel buffer.

## See Also

### Callbacks

- [`CVPixelBufferReleaseBytesCallback`](cvpixelbufferreleasebytescallback.md) — A type that defines a release callback function.
