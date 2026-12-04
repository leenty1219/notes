---
title: "CVPixelBufferGetBaseAddress(_:)"
path: /documentation/corevideo/cvpixelbuffergetbaseaddress(_:)
url: https://developer.apple.com/documentation/corevideo/cvpixelbuffergetbaseaddress(_:)
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVPixelBufferGetBaseAddress(_:)

*Function*

Returns the base address of the pixel buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CVPixelBufferGetBaseAddress(_ pixelBuffer: CVPixelBuffer) -> UnsafeMutableRawPointer?
```

## Parameters

- `pixelBuffer`: The pixel buffer whose base address you want to obtain.

## Return Value

The base address of the pixel buffer.

## Discussion

The pointer returned by this function depends on the type of buffer and the conditions under which it was created.

- For chunky buffers, returns a pointer to the pixel at (0,0) in the buffer.
- For planar buffers, returns a pointer to a [`CVPlanarComponentInfo`](cvplanarcomponentinfo.md) structure, or `NULL` if no such structure is present.

Because this function returns `NULL` for some planar buffers, you should call [`CVPixelBufferGetBaseAddressOfPlane(_:_:)`](cvpixelbuffergetbaseaddressofplane(____)~2c95ad.md) and [`CVPixelBufferGetBytesPerRowOfPlane(_:_:)`](cvpixelbuffergetbytesperrowofplane(____)~1d16cc.md) to get information about a planar buffer.

Retrieving the base address for a pixel buffer requires that the buffer base address be locked using the [`CVPixelBufferLockBaseAddress(_:_:)`](cvpixelbufferlockbaseaddress(____)~9c2a7b.md) function.

## See Also

### Inspecting Pixel Buffers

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
- [`CVPixelBufferIsCompatibleWithAttributes(_:_:)`](cvpixelbufferiscompatiblewithattributes(____)~96a4bc.md)
