---
title: "CVOpenGLESTextureCacheFlush(_:_:)"
path: /documentation/corevideo/cvopenglestexturecacheflush(_:_:)
url: https://developer.apple.com/documentation/corevideo/cvopenglestexturecacheflush(_:_:)
kind: func
module: Core Video
platforms: "iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)"
---

# CVOpenGLESTextureCacheFlush(_:_:)

*Function*

Performs internal housekeeping/recycling operations on a texture cache.

**Availability:** iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)

```swift
func CVOpenGLESTextureCacheFlush(_ textureCache: CVOpenGLESTextureCache, _ options: CVOptionFlags)
```

## Parameters

- `textureCache`: The texture cache object to flush.
- `options`: Options for the flush operation. This parameter is currently unused and should be set to `0`.

## Discussion

The texture cache automatically flushes currently unused resources when you call the [`CVOpenGLESTextureCacheCreateTextureFromImage(_:_:_:_:_:_:_:_:_:_:_:_:)`](cvopenglestexturecachecreatetexturefromimage(________________________)~597a3e.md) function, but can you can also flush the cache explicitly by calling this function. The EAGLContext associated with the cache may be used to delete or unbind textures.

## See Also

### Functions

- [`CVOpenGLESTextureCacheCreate(_:_:_:_:_:)`](cvopenglestexturecachecreate(__________)~ac653d.md) — Creates a new Core Video texture cache. *(deprecated)*
- [`CVOpenGLESTextureCacheCreateTextureFromImage(_:_:_:_:_:_:_:_:_:_:_:_:)`](cvopenglestexturecachecreatetexturefromimage(________________________)~597a3e.md) — Creates a [`CVOpenGLESTexture`](cvopenglestexture.md) object from an existing [`CVImageBuffer`](cvimagebuffer.md). *(deprecated)*
- [`CVOpenGLESTextureCacheGetTypeID()`](cvopenglestexturecachegettypeid().md) — Returns the Core Foundation type identifier for a Core Video texture cache. *(deprecated)*
