---
title: "CVPixelBufferCreateWithBytes(_:_:_:_:_:_:_:_:_:_:)"
path: /documentation/corevideo/cvpixelbuffercreatewithbytes(_:_:_:_:_:_:_:_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvpixelbuffercreatewithbytes(_:_:_:_:_:_:_:_:_:_:)
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVPixelBufferCreateWithBytes(_:_:_:_:_:_:_:_:_:_:)

*Function*

Creates a pixel buffer for a given size and pixel format containing data specified by a memory location.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CVPixelBufferCreateWithBytes(_ allocator: CFAllocator?, _ width: Int, _ height: Int, _ pixelFormatType: OSType, _ baseAddress: UnsafeMutableRawPointer, _ bytesPerRow: Int, _ releaseCallback: CVPixelBufferReleaseBytesCallback?, _ releaseRefCon: UnsafeMutableRawPointer?, _ pixelBufferAttributes: CFDictionary?, _ pixelBufferOut: UnsafeMutablePointer<CVPixelBuffer?>) -> CVReturn
```

## Parameters

- `allocator`: The allocator to use for creating the buffer pool. Pass [`kCFAllocatorDefault`](../corefoundation/kcfallocatordefault.md) for the `allocator` parameter to use the default allocator. See [Predefined Allocators](../corefoundation/predefined-allocators.md) for additional values you can use.
- `width`: The width of the pixel buffer, in pixels.
- `height`: The height of the pixel buffer, in pixels.
- `pixelFormatType`: The pixel format identified by its respective four character code (type `OSType`).
- `baseAddress`: A pointer to the base address of the memory storing the pixels.
- `bytesPerRow`: The row bytes of the pixel storage memory.
- `releaseCallback`: The callback function to be called when the pixel buffer is destroyed. This callback allows the owner of the pixels to free the memory. See [`CVPixelBufferReleaseBytesCallback`](cvpixelbufferreleasebytescallback.md) for more information.
- `releaseRefCon`: The user data identifying the pixel buffer. This value is passed to your pixel buffer release callback.
- `pixelBufferAttributes`: A Core Foundation dictionary with additional attributes for a pixel buffer. This parameter is optional. See [Pixel Buffer Attribute Keys](pixel-buffer-attribute-keys.md) for more details.
- `pixelBufferOut`: On output, the newly created pixel buffer. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Return Value

A Core Video result code. See [Result Codes](result-codes.md) for possible values.

## Discussion

Some of the parameters specified in this call override equivalent pixel buffer attributes. For example, if you define the `kCVPixelBufferWidth` and `kCVPixelBufferHeight` keys in the pixel buffer attributes parameter (`pixelBufferAttributes`), these values are overridden by the `width` and `height` parameters.

## See Also

### Creating pixel buffers

- [`CVPixelBufferCreate(_:_:_:_:_:_:)`](cvpixelbuffercreate(____________)~556ebf.md) — Creates a single pixel buffer for a given size and pixel format.
- [`CVPixelBufferCreateWithPlanarBytes(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](cvpixelbuffercreatewithplanarbytes(______________________________)~8e9a6a.md) — Creates a single pixel buffer in planar format for a given size and pixel format containing data specified by a memory location.
- [`CVPixelBufferCreateWithIOSurface(_:_:_:_:)`](cvpixelbuffercreatewithiosurface(________)~9103fb.md) — Creates a single pixel buffer for the IO surface that you specify.
