---
title: "CVOpenGLESTextureCacheGetTypeID()"
path: /documentation/corevideo/cvopenglestexturecachegettypeid()
url: https://developer.apple.com/documentation/corevideo/cvopenglestexturecachegettypeid()
kind: func
module: Core Video
platforms: "iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)"
---

# CVOpenGLESTextureCacheGetTypeID()

*Function*

Returns the Core Foundation type identifier for a Core Video texture cache.

**Availability:** iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)

```swift
func CVOpenGLESTextureCacheGetTypeID() -> CFTypeID
```

## Return Value

The Core Foundation type identifier for the `CVOpenGLESTextureCacheRef` type.

## See Also

### Functions

- [`CVOpenGLESTextureCacheCreate(_:_:_:_:_:)`](cvopenglestexturecachecreate(__________)~ac653d.md) — Creates a new Core Video texture cache. *(deprecated)*
- [`CVOpenGLESTextureCacheCreateTextureFromImage(_:_:_:_:_:_:_:_:_:_:_:_:)`](cvopenglestexturecachecreatetexturefromimage(________________________)~597a3e.md) — Creates a [`CVOpenGLESTexture`](cvopenglestexture.md) object from an existing [`CVImageBuffer`](cvimagebuffer.md). *(deprecated)*
- [`CVOpenGLESTextureCacheFlush(_:_:)`](cvopenglestexturecacheflush(____)~fb7a61.md) — Performs internal housekeeping/recycling operations on a texture cache. *(deprecated)*
