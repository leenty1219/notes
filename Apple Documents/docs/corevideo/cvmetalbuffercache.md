---
title: "CVMetalBufferCache"
path: /documentation/corevideo/cvmetalbuffercache
url: https://developer.apple.com/documentation/corevideo/cvmetalbuffercache
kind: class
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# CVMetalBufferCache

*Class*

A cache used to create and manage Metal buffer objects.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
class CVMetalBufferCache
```

## Overview

A Core Video Metal buffer cache creates and manages [`CVMetalBuffer`](cvmetalbuffer.md) buffers. You use a Metal buffer cache to directly read from or write to GPU-based Core Video image buffers in rendering, or for sharing data with Metal kernels.

## Topics

### Functions

- [`CVMetalBufferCacheCreate(_:_:_:_:)`](cvmetalbuffercachecreate(________)~3c7548.md)
- [`CVMetalBufferCacheCreateBufferFromImage(_:_:_:_:)`](cvmetalbuffercachecreatebufferfromimage(________)~510b5e.md)
- [`CVMetalBufferCacheFlush(_:_:)`](cvmetalbuffercacheflush(____)~5cd3bd.md)
- [`CVMetalBufferCacheGetTypeID()`](cvmetalbuffercachegettypeid().md)
- [`CVMetalBufferGetBuffer(_:)`](cvmetalbuffergetbuffer(__)~aa66e0.md)
- [`CVMetalBufferGetTypeID()`](cvmetalbuffergettypeid().md)

### Data Types

- [`CVMetalBuffer`](cvmetalbuffer.md)

### Constants

- [`kCVMetalBufferCacheMaximumBufferAgeKey`](kcvmetalbuffercachemaximumbufferagekey.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Metal

- [CVMetalTextureCache](cvmetaltexturecache-q3j.md) — A cache used to create and manage Metal texture objects.
- [CVMetalTexture](cvmetaltexture-q3g.md) — A texture-based image buffer that supplies source image data for use with the Metal framework.
