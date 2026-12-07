---
title: "CVMetalBufferCacheCreateBufferFromImage(_:_:_:_:)"
path: /documentation/corevideo/cvmetalbuffercachecreatebufferfromimage(_:_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvmetalbuffercachecreatebufferfromimage(_:_:_:_:)
kind: func
module: Core Video
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+"
---

# CVMetalBufferCacheCreateBufferFromImage(_:_:_:_:)

*Function*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+

```swift
func CVMetalBufferCacheCreateBufferFromImage(_ allocator: CFAllocator?, _ bufferCache: CVMetalBufferCache, _ imageBuffer: CVImageBuffer, _ bufferOut: UnsafeMutablePointer<CVMetalBuffer?>) -> CVReturn
```

## Parameters

- `allocator`: The CFAllocatorRef to use for allocating the CVMetalBuffer object. May be NULL.
- `bufferCache`: The buffer cache object that will manage the buffer.
- `bufferOut`: The newly created buffer object will be placed here.

## Return Value

Returns kCVReturnSuccess on success

## Discussion

Creates a CVMetalBuffer object from an existing CVImageBuffer

Creates or returns a cached CVMetalBuffer object mapped to the CVImageBuffer. This creates a live binding between the CVImageBuffer and underlying CVMetalBuffer buffer object.

```
        IMPORTANT NOTE: Clients should retain CVMetalBuffer objects until they are done using the images in them.
        Retaining a CVMetalBuffer is your way to indicate that you're still using the image in the buffer, and that it should not be recycled yet.
```

## See Also

### Functions

- [`CVMetalBufferCacheCreate(_:_:_:_:)`](cvmetalbuffercachecreate(________)~3c7548.md)
- [`CVMetalBufferCacheFlush(_:_:)`](cvmetalbuffercacheflush(____)~5cd3bd.md)
- [`CVMetalBufferCacheGetTypeID()`](cvmetalbuffercachegettypeid().md)
- [`CVMetalBufferGetBuffer(_:)`](cvmetalbuffergetbuffer(__)~aa66e0.md)
- [`CVMetalBufferGetTypeID()`](cvmetalbuffergettypeid().md)
