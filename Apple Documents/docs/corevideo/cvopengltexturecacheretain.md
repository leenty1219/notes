---
title: "CVOpenGLTextureCacheRetain"
path: /documentation/corevideo/cvopengltexturecacheretain
url: https://developer.apple.com/documentation/corevideo/cvopengltexturecacheretain
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLTextureCacheRetain

*Function*

Retains a texture cache object.

**Availability:** macOS 10.4+ (deprecated 10.14)

```occ
extern CVOpenGLTextureCacheRefCVOpenGLTextureCacheRetain(CVOpenGLTextureCacheRef textureCache);
```

## Parameters

- `textureCache`: The texture cache object that you want to retain.

## Discussion

This function is equivalent to [`CFRetain`](../corefoundation/cfretain.md), but is `NULL` safe.

## See Also

### Functions

- [`CVOpenGLTextureCacheCreate(_:_:_:_:_:_:)`](cvopengltexturecachecreate(____________)~326484.md) — Creates a new texture cache. *(deprecated)*
- [`CVOpenGLTextureCacheCreateTextureFromImage(_:_:_:_:_:)`](cvopengltexturecachecreatetexturefromimage(__________)~fb9060.md) — Creates a CVOpenGLTexture object from an existing [CVImageBuffer](cvimagebuffer-q40.md). *(deprecated)*
- [`CVOpenGLTextureCacheFlush(_:_:)`](cvopengltexturecacheflush(____)~63e80a.md) — Performs internal housekeeping/recycling operations on the cache. *(deprecated)*
- [`CVOpenGLTextureCacheRelease`](cvopengltexturecacherelease.md) — Releases a texture cache object. *(deprecated)*
- [`CVOpenGLTextureCacheGetTypeID()`](cvopengltexturecachegettypeid().md) — Returns the Core Foundation type identifier for a the texture cache. *(deprecated)*
