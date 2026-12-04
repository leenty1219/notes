---
title: "CVOpenGLTextureCacheCreateTextureFromImage(_:_:_:_:_:)"
path: /documentation/corevideo/cvopengltexturecachecreatetexturefromimage(_:_:_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvopengltexturecachecreatetexturefromimage(_:_:_:_:_:)
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLTextureCacheCreateTextureFromImage(_:_:_:_:_:)

*Function*

Creates a CVOpenGLTexture object from an existing [CVImageBuffer](cvimagebuffer-q40.md).

**Availability:** macOS 10.4+ (deprecated 10.14)

```swift
func CVOpenGLTextureCacheCreateTextureFromImage(_ allocator: CFAllocator?, _ textureCache: CVOpenGLTextureCache, _ sourceImage: CVImageBuffer, _ attributes: CFDictionary?, _ textureOut: UnsafeMutablePointer<CVOpenGLTexture?>) -> CVReturn
```

## Parameters

- `allocator`: The `CFAllocatorRef` to use for allocating the `CVOpenGLTexture` object.  May be `NULL`.
- `textureCache`: The texture cache object that will manage the texture.
- `sourceImage`: The source `CVImageBuffer` for which to create an `CVOpenGLTexture`.
- `attributes`: *This parameter is not currently supported and is for future use only.*

  The desired buffer attributes for the `CVOpenGLTexture`.
- `textureOut`: Upon return, contains the newly created texture.

## Return Value

Returns [`kCVReturnSuccess`](kcvreturnsuccess.md) on success.

## See Also

### Functions

- [`CVOpenGLTextureCacheCreate(_:_:_:_:_:_:)`](cvopengltexturecachecreate(____________)~326484.md) — Creates a new texture cache. *(deprecated)*
- [`CVOpenGLTextureCacheFlush(_:_:)`](cvopengltexturecacheflush(____)~63e80a.md) — Performs internal housekeeping/recycling operations on the cache. *(deprecated)*
- [`CVOpenGLTextureCacheGetTypeID()`](cvopengltexturecachegettypeid().md) — Returns the Core Foundation type identifier for a the texture cache. *(deprecated)*
