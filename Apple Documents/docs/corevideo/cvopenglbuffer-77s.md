---
title: "CVOpenGLBuffer"
path: /documentation/corevideo/cvopenglbuffer-77s
url: https://developer.apple.com/documentation/corevideo/cvopenglbuffer-77s
kind: collectionGroup
module: Core Video
---

# CVOpenGLBuffer

*API Collection*

An image buffer used to store image data in video memory.

## Topics

### Functions

- [`CVOpenGLBufferCreate(_:_:_:_:_:)`](cvopenglbuffercreate(__________)~54cfc5.md) — Creates a new Core Video OpenGL buffer that can be used for OpenGL rendering purposes *(deprecated)*
- [`CVOpenGLBufferAttach(_:_:_:_:_:)`](cvopenglbufferattach(__________)~fcf9b0.md) — Attaches an OpenGL context to a Core Video OpenGL buffer. *(deprecated)*
- [`CVOpenGLBufferGetAttributes(_:)`](cvopenglbuffergetattributes(__)~b79f4a.md) — Obtains the attributes of a Core Video OpenGL buffer. *(deprecated)*
- [`CVOpenGLBufferGetTypeID()`](cvopenglbuffergettypeid().md) — Obtains the Core Foundation type ID for the OpenGL buffer type. *(deprecated)*

### Data Types

- [`CVOpenGLBuffer`](cvopenglbuffer.md) — A reference to a Core Video OpenGL buffer object.

### Constants

- [`kCVOpenGLBufferHeight`](kcvopenglbufferheight.md) — The height of the buffer. *(deprecated)*
- [`kCVOpenGLBufferInternalFormat`](kcvopenglbufferinternalformat.md) — The OpenGL internal format of this buffer. *(deprecated)*
- [`kCVOpenGLBufferMaximumMipmapLevel`](kcvopenglbuffermaximummipmaplevel.md) — The maximum mipmap level for this buffer. *(deprecated)*
- [`kCVOpenGLBufferTarget`](kcvopenglbuffertarget.md) — The OpenGL target for this buffer. *(deprecated)*
- [`kCVOpenGLBufferWidth`](kcvopenglbufferwidth.md) — The width of the buffer. *(deprecated)*

## See Also

### OpenGL

- [CVOpenGLTextureCache](cvopengltexturecache-780.md) — A cache used to create and manage OpenGL texture objects.
- [CVOpenGLTexture](cvopengltexture-782.md) — A texture-based image buffer that supplies source image data to OpenGL.
- [CVOpenGLBufferPool](cvopenglbufferpool-77j.md) — A utility object for managing a set of recyclable OpenGL buffer objects.
