---
title: "CVMetalBufferCacheCreate(_:_:_:_:)"
path: /documentation/corevideo/cvmetalbuffercachecreate(_:_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvmetalbuffercachecreate(_:_:_:_:)
kind: func
module: Core Video
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+"
---

# CVMetalBufferCacheCreate(_:_:_:_:)

*Function*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+

```swift
func CVMetalBufferCacheCreate(_ allocator: CFAllocator?, _ cacheAttributes: CFDictionary?, _ metalDevice: any MTLDevice, _ cacheOut: UnsafeMutablePointer<CVMetalBufferCache?>) -> CVReturn
```

## Parameters

- `allocator`: The CFAllocatorRef to use for allocating the cache.  May be NULL.
- `cacheAttributes`: A CFDictionaryRef containing the attributes of the cache itself. May be NULL.
- `metalDevice`: The Metal device for which the buffer objects will be created.
- `cacheOut`: The newly created buffer cache will be placed here

## Return Value

Returns kCVReturnSuccess on success

## Discussion

Creates a new Buffer Cache.

## See Also

### Functions

- [`CVMetalBufferCacheCreateBufferFromImage(_:_:_:_:)`](cvmetalbuffercachecreatebufferfromimage(________)~510b5e.md)
- [`CVMetalBufferCacheFlush(_:_:)`](cvmetalbuffercacheflush(____)~5cd3bd.md)
- [`CVMetalBufferCacheGetTypeID()`](cvmetalbuffercachegettypeid().md)
- [`CVMetalBufferGetBuffer(_:)`](cvmetalbuffergetbuffer(__)~aa66e0.md)
- [`CVMetalBufferGetTypeID()`](cvmetalbuffergettypeid().md)
