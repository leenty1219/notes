---
title: "CVOpenGLBufferPool"
path: /documentation/corevideo/cvopenglbufferpool-77j
url: https://developer.apple.com/documentation/corevideo/cvopenglbufferpool-77j
kind: collectionGroup
module: Core Video
---

# CVOpenGLBufferPool

*API Collection*

A utility object for managing a set of recyclable OpenGL buffer objects.

## Topics

### Functions

- [`CVOpenGLBufferPoolCreate(_:_:_:_:)`](cvopenglbufferpoolcreate(________)~ee8a12.md) — Creates a new OpenGL buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolCreateOpenGLBuffer(_:_:_:)`](cvopenglbufferpoolcreateopenglbuffer(______)~641225.md) — Creates a new OpenGL buffer from an OpenGL buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolGetAttributes(_:)`](cvopenglbufferpoolgetattributes(__)~ff60a6.md) — Returns the pool attributes dictionary for an Open GL buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolGetOpenGLBufferAttributes(_:)`](cvopenglbufferpoolgetopenglbufferattributes(__)~a816cf.md) — Returns the attributes of OpenGL buffers that will be created from a buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolGetTypeID()`](cvopenglbufferpoolgettypeid().md) — Obtains the Core Foundation ID for the OpenGL buffer pool type. *(deprecated)*

### Data Types

- [`CVOpenGLBufferPool`](cvopenglbufferpool.md) — A reference to an OpenGL buffer pool object.

### Constants

- [`kCVOpenGLBufferPoolMaximumBufferAgeKey`](kcvopenglbufferpoolmaximumbufferagekey.md) — The maximum time that unused buffers should be kept before they are deallocated (type `CFAbsoluteTime`). *(deprecated)*
- [`kCVOpenGLBufferPoolMinimumBufferCountKey`](kcvopenglbufferpoolminimumbuffercountkey.md) — The minimum number of buffers to be kept in the pool (type `CFNumber`). *(deprecated)*

## See Also

### Related Documentation

- [Core Video Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreVideo/CVProg_Intro/CVProg_Intro.html#//apple_ref/doc/uid/TP40001536)

### OpenGL

- [CVOpenGLTextureCache](cvopengltexturecache-780.md) — A cache used to create and manage OpenGL texture objects.
- [CVOpenGLTexture](cvopengltexture-782.md) — A texture-based image buffer that supplies source image data to OpenGL.
- [CVOpenGLBuffer](cvopenglbuffer-77s.md) — An image buffer used to store image data in video memory.
