---
title: "CVMetalTextureCacheCreate(_:_:_:_:_:)"
path: /documentation/corevideo/cvmetaltexturecachecreate(_:_:_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvmetaltexturecachecreate(_:_:_:_:_:)
kind: func
module: Core Video
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# CVMetalTextureCacheCreate(_:_:_:_:_:)

*Function*

Creates a new texture cache.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
func CVMetalTextureCacheCreate(_ allocator: CFAllocator?, _ cacheAttributes: CFDictionary?, _ metalDevice: any MTLDevice, _ textureAttributes: CFDictionary?, _ cacheOut: UnsafeMutablePointer<CVMetalTextureCache?>) -> CVReturn
```

## Parameters

- `allocator`: The memory allocator for the texture.
- `cacheAttributes`: A dictionary specifying options for the cache’s behavior, or `NULL` to use default options. For applicable keys and values, see [Cache Attributes](cvmetaltexturecache-cache-attributes.md).
- `metalDevice`: The Metal device used to create texture objects.
- `textureAttributes`: A dictionary specifying options for creating textures from the cache, or `NULL` to use default options.
- `cacheOut`: Upon return, contains the newly created texture cache. When this value is `NULL`, an error occurred in texture creation.

## Return Value

Upon successful creation of the texture cache, this function returns [`kCVReturnSuccess`](kcvreturnsuccess.md).

## See Also

### Functions

- [`CVMetalTextureCacheCreateTextureFromImage(_:_:_:_:_:_:_:_:_:)`](cvmetaltexturecachecreatetexturefromimage(__________________)~176e73.md) — Creates a Core Video Metal texture buffer from an existing image buffer.
- [`CVMetalTextureCacheFlush(_:_:)`](cvmetaltexturecacheflush(____)~a4ca31.md) — Manually flushes the contents of the provided texture cache.
- [`CVMetalTextureCacheGetTypeID()`](cvmetaltexturecachegettypeid().md) — Returns the Core Foundation type identifier for a Core Video Metal texture cache.
