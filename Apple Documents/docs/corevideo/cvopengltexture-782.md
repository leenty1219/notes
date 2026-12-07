---
title: "CVOpenGLTexture"
path: /documentation/corevideo/cvopengltexture-782
url: https://developer.apple.com/documentation/corevideo/cvopengltexture-782
kind: collectionGroup
module: Core Video
---

# CVOpenGLTexture

*API Collection*

A texture-based image buffer that supplies source image data to OpenGL.

## Overview

Core Video OpenGL textures are texture-based image buffers used for supplying source image data to OpenGL.

## Topics

### Inspecting Textures

- [`CVOpenGLTextureGetName(_:)`](cvopengltexturegetname(__)~dba196.md) — Returns the texture target name of a CoreVideo OpenGL texture. *(deprecated)*
- [`CVOpenGLTextureGetTarget(_:)`](cvopengltexturegettarget(__)~a00623.md) — Returns the texture target (for example, `GL_TEXTURE_2D`) of an OpenGL texture. *(deprecated)*
- [`CVOpenGLTextureGetCleanTexCoords(_:_:_:_:_:)`](cvopengltexturegetcleantexcoords(__________)~e181fe.md) — Returns the texture coordinates for the part of the image that should be displayed. *(deprecated)*
- [`CVOpenGLTextureIsFlipped(_:)`](cvopengltextureisflipped(__)~bc291c.md) — Determines whether an OpenGL texture is flipped vertically. *(deprecated)*
- [`CVOpenGLTextureGetTypeID()`](cvopengltexturegettypeid().md) — Obtains the Core Foundation ID for the Core Video OpenGL texture type. *(deprecated)*

### Data Types

- [`CVOpenGLTexture`](cvopengltexture.md) — A reference to an OpenGL texture-based image buffer object.

## See Also

### OpenGL

- [CVOpenGLTextureCache](cvopengltexturecache-780.md) — A cache used to create and manage OpenGL texture objects.
- [CVOpenGLBuffer](cvopenglbuffer-77s.md) — An image buffer used to store image data in video memory.
- [CVOpenGLBufferPool](cvopenglbufferpool-77j.md) — A utility object for managing a set of recyclable OpenGL buffer objects.
