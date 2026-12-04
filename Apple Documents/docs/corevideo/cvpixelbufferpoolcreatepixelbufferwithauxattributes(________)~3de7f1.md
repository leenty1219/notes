---
title: "CVPixelBufferPoolCreatePixelBufferWithAuxAttributes(_:_:_:_:)"
path: /documentation/corevideo/cvpixelbufferpoolcreatepixelbufferwithauxattributes(_:_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferpoolcreatepixelbufferwithauxattributes(_:_:_:_:)
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVPixelBufferPoolCreatePixelBufferWithAuxAttributes(_:_:_:_:)

*Function*

Creates a new pixel buffer with auxiliary attributes from the pool.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CVPixelBufferPoolCreatePixelBufferWithAuxAttributes(_ allocator: CFAllocator?, _ pixelBufferPool: CVPixelBufferPool, _ auxAttributes: CFDictionary?, _ pixelBufferOut: UnsafeMutablePointer<CVPixelBuffer?>) -> CVReturn
```

## Parameters

- `allocator`: The allocator to use for creating the buffer pool. Pass [`kCFAllocatorDefault`](../corefoundation/kcfallocatordefault.md) to use the default allocator. See [Predefined Allocators](../corefoundation/predefined-allocators.md) for additional values you can use.
- `pixelBufferPool`: The pixel buffer pool for creating the new pixel buffer.
- `auxAttributes`: An optional dictionary of auxiliary attributes that describes the allocation request. See the Constants topic group below for possible values.
- `pixelBufferOut`: On output, the newly created pixel buffer.

## Return Value

A Core Video result code. See [Result Codes](result-codes.md) for possible values.

## Discussion

This function creates a new [`CVPixelBuffer`](cvpixelbuffer.md) object using the pixel buffer attributes specified during pool creation and the attributes specified in the `auxAttributes` parameter.

## See Also

### Creating pools

- [`CVPixelBufferPoolCreate(_:_:_:_:)`](cvpixelbufferpoolcreate(________)~dccc33.md) — Creates a pixel buffer pool using the allocator and attributes that you specify.
- [`CVPixelBufferPoolCreatePixelBuffer(_:_:_:)`](cvpixelbufferpoolcreatepixelbuffer(______)~af634f.md) — Creates a pixel buffer from a pixel buffer pool, using the allocator that you specify.
