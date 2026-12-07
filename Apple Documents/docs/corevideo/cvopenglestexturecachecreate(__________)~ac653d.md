---
title: "CVOpenGLESTextureCacheCreate(_:_:_:_:_:)"
path: /documentation/corevideo/cvopenglestexturecachecreate(_:_:_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvopenglestexturecachecreate(_:_:_:_:_:)
kind: func
module: Core Video
platforms: "iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)"
---

# CVOpenGLESTextureCacheCreate(_:_:_:_:_:)

*Function*

Creates a new Core Video texture cache.

**Availability:** iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)

```swift
func CVOpenGLESTextureCacheCreate(_ allocator: CFAllocator?, _ cacheAttributes: CFDictionary?, _ eaglContext: CVEAGLContext, _ textureAttributes: CFDictionary?, _ cacheOut: UnsafeMutablePointer<CVOpenGLESTextureCache?>) -> CVReturn
```

## Parameters

- `allocator`: The [`CFAllocator`](../corefoundation/cfallocator.md) to use for allocating the texture cache. This parameter can be `NULL`.
- `cacheAttributes`: A [`CFDictionary`](../corefoundation/cfdictionary.md) containing the attributes of the texture cache itself. This parameter can be `NULL`.
- `eaglContext`: The OpenGLES 2.0 context into which the texture objects will be created. OpenGLES 1.x contexts are not supported.
- `textureAttributes`: A [`CFDictionary`](../corefoundation/cfdictionary.md) containing the attributes to be used for creating the [`CVOpenGLESTexture`](cvopenglestexture.md) objects. This parameter can be `NULL`.
- `cacheOut`: A pointer to a `CVOpenGLESTextureCacheRef` where the newly created texture cache will be placed.

## Return Value

Upon successful creation of the texture cache, this function returns [`kCVReturnSuccess`](kcvreturnsuccess.md).

## See Also

### Functions

- [`CVOpenGLESTextureCacheCreateTextureFromImage(_:_:_:_:_:_:_:_:_:_:_:_:)`](cvopenglestexturecachecreatetexturefromimage(________________________)~597a3e.md) — Creates a [`CVOpenGLESTexture`](cvopenglestexture.md) object from an existing [`CVImageBuffer`](cvimagebuffer.md). *(deprecated)*
- [`CVOpenGLESTextureCacheFlush(_:_:)`](cvopenglestexturecacheflush(____)~fb7a61.md) — Performs internal housekeeping/recycling operations on a texture cache. *(deprecated)*
- [`CVOpenGLESTextureCacheGetTypeID()`](cvopenglestexturecachegettypeid().md) — Returns the Core Foundation type identifier for a Core Video texture cache. *(deprecated)*
