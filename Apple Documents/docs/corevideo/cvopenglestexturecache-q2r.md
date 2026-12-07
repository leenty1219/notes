---
title: "CVOpenGLESTextureCache"
path: /documentation/corevideo/cvopenglestexturecache-q2r
url: https://developer.apple.com/documentation/corevideo/cvopenglestexturecache-q2r
kind: collectionGroup
module: Core Video
---

# CVOpenGLESTextureCache

*API Collection*

A cache used to create and manage OpenGL ES texture objects.

## Overview

Core Video uses OpenGL ES texture caches to cache and manage [`CVOpenGLESTexture`](cvopenglestexture.md) textures. These texture caches provide you with a way to directly read and write buffers with various pixel formats, such as 420v or BGRA, from GL ES.

## Topics

### Functions

- [`CVOpenGLESTextureCacheCreate(_:_:_:_:_:)`](cvopenglestexturecachecreate(__________)~ac653d.md) — Creates a new Core Video texture cache. *(deprecated)*
- [`CVOpenGLESTextureCacheCreateTextureFromImage(_:_:_:_:_:_:_:_:_:_:_:_:)`](cvopenglestexturecachecreatetexturefromimage(________________________)~597a3e.md) — Creates a [`CVOpenGLESTexture`](cvopenglestexture.md) object from an existing [`CVImageBuffer`](cvimagebuffer.md). *(deprecated)*
- [`CVOpenGLESTextureCacheFlush(_:_:)`](cvopenglestexturecacheflush(____)~fb7a61.md) — Performs internal housekeeping/recycling operations on a texture cache. *(deprecated)*
- [`CVOpenGLESTextureCacheGetTypeID()`](cvopenglestexturecachegettypeid().md) — Returns the Core Foundation type identifier for a Core Video texture cache. *(deprecated)*

### Data Types

- [`CVOpenGLESTextureCache`](cvopenglestexturecache.md)
- [`CVEAGLContext`](cveaglcontext.md) — A type that resolves to an [`EAGLContext`](../opengles/eaglcontext.md) pointer when appropriate.

### Constants

- [Cache Attributes](cvopenglestexturecache-cache-attributes.md) — Attributes for the texture cache.

## See Also

### OpenGL ES

- [CVOpenGLESTexture](cvopenglestexture-q2s.md) — A texture-based image buffer that supplies source image data to OpenGL ES.
