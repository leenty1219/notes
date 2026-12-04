---
title: "CVPixelBufferIsCompatibleWithAttributes(_:_:)"
path: /documentation/corevideo/cvpixelbufferiscompatiblewithattributes(_:_:)
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferiscompatiblewithattributes(_:_:)
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 4.0+, visionOS 1.0+, watchOS 1.0+"
---

# CVPixelBufferIsCompatibleWithAttributes(_:_:)

*Function*

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 4.0+, visionOS 1.0+, watchOS 1.0+

```swift
func CVPixelBufferIsCompatibleWithAttributes(_ pixelBuffer: CVPixelBuffer, _ attributes: CFDictionary?) -> Bool
```

## Parameters

- `pixelBuffer`: PixelBuffer to check for compatibility.
- `attributes`: Creation attributes which pixel buffer should have.

## Discussion

Returns true if given pixel buffer is compatible with pixelBufferAttributes dictionary.

## See Also

### Inspecting Pixel Buffers

- [`CVPixelBufferGetBaseAddress(_:)`](cvpixelbuffergetbaseaddress(__)~7c14d1.md) — Returns the base address of the pixel buffer.
- [`CVPixelBufferGetBaseAddressOfPlane(_:_:)`](cvpixelbuffergetbaseaddressofplane(____)~2c95ad.md) — Returns the base address of the plane at the specified plane index.
- [`CVPixelBufferGetBytesPerRow(_:)`](cvpixelbuffergetbytesperrow(__)~246ff3.md) — Returns the number of bytes per row of the pixel buffer.
- [`CVPixelBufferGetBytesPerRowOfPlane(_:_:)`](cvpixelbuffergetbytesperrowofplane(____)~1d16cc.md) — Returns the number of bytes per row for a plane at the specified index in the pixel buffer.
- [`CVPixelBufferGetHeight(_:)`](cvpixelbuffergetheight(__)~63a597.md) — Returns the height of the pixel buffer.
- [`CVPixelBufferGetHeightOfPlane(_:_:)`](cvpixelbuffergetheightofplane(____)~2a3690.md) — Returns the height of the plane at planeIndex in the pixel buffer.
- [`CVPixelBufferGetWidth(_:)`](cvpixelbuffergetwidth(__)~5f7af5.md) — Returns the width of the pixel buffer.
- [`CVPixelBufferGetWidthOfPlane(_:_:)`](cvpixelbuffergetwidthofplane(____)~2d66d9.md) — Returns the width of the plane at a given index in the pixel buffer.
- [`CVPixelBufferIsPlanar(_:)`](cvpixelbufferisplanar(__)~314a2b.md) — Determines whether the pixel buffer is planar.
- [`CVPixelBufferGetPlaneCount(_:)`](cvpixelbuffergetplanecount(__)~e0a012.md) — Returns number of planes of the pixel buffer.
- [`CVPixelBufferGetDataSize(_:)`](cvpixelbuffergetdatasize(__)~d2d8c0.md) — Returns the data size for contiguous planes of the pixel buffer.
- [`CVPixelBufferGetPixelFormatType(_:)`](cvpixelbuffergetpixelformattype(__)~c379a4.md) — Returns the pixel format type of the pixel buffer.
- [`CVPixelBufferGetExtendedPixels(_:_:_:_:_:)`](cvpixelbuffergetextendedpixels(__________)~9e6ff4.md) — Returns the amount of extended pixel padding in the pixel buffer.
- [`CVPixelBufferGetIOSurface(_:)`](cvpixelbuffergetiosurface(__)~5adcd9.md) — Returns the IOSurface backing the pixel buffer, or `NULL` if it is not backed by an IOSurface.
- [`CVPixelBufferCreateResolvedAttributesDictionary(_:_:_:)`](cvpixelbuffercreateresolvedattributesdictionary(______)~a8d402.md) — Resolves an array of `CFDictionary` objects describing various pixel buffer attributes into a single dictionary.
