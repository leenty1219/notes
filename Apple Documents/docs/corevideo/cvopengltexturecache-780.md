---
title: "CVOpenGLTextureCache"
path: /documentation/corevideo/cvopengltexturecache-780
url: https://developer.apple.com/documentation/corevideo/cvopengltexturecache-780
kind: collectionGroup
module: Core Video
---

# CVOpenGLTextureCache

*API Collection*

A cache used to create and manage OpenGL texture objects.

## Topics

### Functions

- [`CVOpenGLTextureCacheCreate(_:_:_:_:_:_:)`](cvopengltexturecachecreate(____________)~326484.md) — Creates a new texture cache. *(deprecated)*
- [`CVOpenGLTextureCacheCreateTextureFromImage(_:_:_:_:_:)`](cvopengltexturecachecreatetexturefromimage(__________)~fb9060.md) — Creates a CVOpenGLTexture object from an existing [CVImageBuffer](cvimagebuffer-q40.md). *(deprecated)*
- [`CVOpenGLTextureCacheFlush(_:_:)`](cvopengltexturecacheflush(____)~63e80a.md) — Performs internal housekeeping/recycling operations on the cache. *(deprecated)*
- [`CVOpenGLTextureCacheGetTypeID()`](cvopengltexturecachegettypeid().md) — Returns the Core Foundation type identifier for a the texture cache. *(deprecated)*

### Data Types

- [`CVOpenGLTextureCache`](cvopengltexturecache.md)

### Constants

- [Cache Attributes](cvopengltexturecache-cache-attributes.md) — Dictionary keys and values for use with the cacheAttributes parameter of [`CVOpenGLTextureCacheCreate(_:_:_:_:_:_:)`](cvopengltexturecachecreate(____________)~326484.md)

## See Also

### OpenGL

- [CVOpenGLTexture](cvopengltexture-782.md) — A texture-based image buffer that supplies source image data to OpenGL.
- [CVOpenGLBuffer](cvopenglbuffer-77s.md) — An image buffer used to store image data in video memory.
- [CVOpenGLBufferPool](cvopenglbufferpool-77j.md) — A utility object for managing a set of recyclable OpenGL buffer objects.
