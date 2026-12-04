---
title: "CVOpenGLESTexture"
path: /documentation/corevideo/cvopenglestexture-q2s
url: https://developer.apple.com/documentation/corevideo/cvopenglestexture-q2s
kind: collectionGroup
module: Core Video
---

# CVOpenGLESTexture

*API Collection*

A texture-based image buffer that supplies source image data to OpenGL ES.

## Overview

Core Video OpenGL ES textures are texture-based image buffers the system uses to supply source image data to OpenGL.

## Topics

### Inspecting Textures

- [`CVOpenGLESTextureGetTarget(_:)`](cvopenglestexturegettarget(__)~7b192f.md) — Returns the texture target for a `CVOpenGLESTextureRef`. *(deprecated)*
- [`CVOpenGLESTextureGetName(_:)`](cvopenglestexturegetname(__)~14a80e.md) — Returns the texture target name for a `CVOpenGLESTextureRef`. *(deprecated)*
- [`CVOpenGLESTextureGetCleanTexCoords(_:_:_:_:_:)`](cvopenglestexturegetcleantexcoords(__________)~0fd9aa.md) — Returns convenient normalized texture coordinates for the part of the image that should be displayed. *(deprecated)*
- [`CVOpenGLESTextureIsFlipped(_:)`](cvopenglestextureisflipped(__)~20dff4.md) — Returns whether the image is flipped vertically or not. *(deprecated)*
- [`CVOpenGLESTextureGetTypeID()`](cvopenglestexturegettypeid().md) — Returns the Core Foundation type identifier for a Core Video texture-based image buffer. *(deprecated)*

### Data Types

- [`CVOpenGLESTexture`](cvopenglestexture.md) — A reference to a Core Video texture-based image buffer.

## See Also

### OpenGL ES

- [CVOpenGLESTextureCache](cvopenglestexturecache-q2r.md) — A cache used to create and manage OpenGL ES texture objects.
