---
title: "CVOpenGLTextureCacheGetTypeID()"
path: /documentation/corevideo/cvopengltexturecachegettypeid()
url: https://developer.apple.com/documentation/corevideo/cvopengltexturecachegettypeid()
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLTextureCacheGetTypeID()

*Function*

Returns the Core Foundation type identifier for a the texture cache.

**Availability:** macOS 10.4+ (deprecated 10.14)

```swift
func CVOpenGLTextureCacheGetTypeID() -> CFTypeID
```

## See Also

### Functions

- [`CVOpenGLTextureCacheCreate(_:_:_:_:_:_:)`](cvopengltexturecachecreate(____________)~326484.md) — Creates a new texture cache. *(deprecated)*
- [`CVOpenGLTextureCacheCreateTextureFromImage(_:_:_:_:_:)`](cvopengltexturecachecreatetexturefromimage(__________)~fb9060.md) — Creates a CVOpenGLTexture object from an existing [CVImageBuffer](cvimagebuffer-q40.md). *(deprecated)*
- [`CVOpenGLTextureCacheFlush(_:_:)`](cvopengltexturecacheflush(____)~63e80a.md) — Performs internal housekeeping/recycling operations on the cache. *(deprecated)*
