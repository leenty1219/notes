---
title: "CVOpenGLTextureCacheCreate(_:_:_:_:_:_:)"
path: /documentation/corevideo/cvopengltexturecachecreate(_:_:_:_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvopengltexturecachecreate(_:_:_:_:_:_:)
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLTextureCacheCreate(_:_:_:_:_:_:)

*Function*

Creates a new texture cache.

**Availability:** macOS 10.4+ (deprecated 10.14)

```swift
func CVOpenGLTextureCacheCreate(_ allocator: CFAllocator?, _ cacheAttributes: CFDictionary?, _ cglContext: CGLContextObj, _ cglPixelFormat: CGLPixelFormatObj, _ textureAttributes: CFDictionary?, _ cacheOut: UnsafeMutablePointer<CVOpenGLTextureCache?>) -> CVReturn
```

## Parameters

- `allocator`: The `CFAllocatorRef` to use for allocating the cache.  May be NULL.
- `cacheAttributes`: A dictionary specifying options for the cache’s behavior, or `NULL` to use default options. For applicable keys and values, see [Cache Attributes](cvopengltexturecache-cache-attributes.md).
- `cglContext`: The OpenGL context into which the texture objects will be created.
- `cglPixelFormat`: The OpenGL pixel format object used to create the passed in OpenGL context.
- `textureAttributes`: A `CFDictionaryRef` containing the attributes to be used for creating the `CVOpenGLTexture` objects.  May be `NULL`.
- `cacheOut`: Upon return, contains the newly created texture cache.

## Return Value

Returns [`kCVReturnSuccess`](kcvreturnsuccess.md) on success.

## See Also

### Functions

- [`CVOpenGLTextureCacheCreateTextureFromImage(_:_:_:_:_:)`](cvopengltexturecachecreatetexturefromimage(__________)~fb9060.md) — Creates a CVOpenGLTexture object from an existing [CVImageBuffer](cvimagebuffer-q40.md). *(deprecated)*
- [`CVOpenGLTextureCacheFlush(_:_:)`](cvopengltexturecacheflush(____)~63e80a.md) — Performs internal housekeeping/recycling operations on the cache. *(deprecated)*
- [`CVOpenGLTextureCacheGetTypeID()`](cvopengltexturecachegettypeid().md) — Returns the Core Foundation type identifier for a the texture cache. *(deprecated)*
