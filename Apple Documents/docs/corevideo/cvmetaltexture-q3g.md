---
title: "CVMetalTexture"
path: /documentation/corevideo/cvmetaltexture-q3g
url: https://developer.apple.com/documentation/corevideo/cvmetaltexture-q3g
kind: collectionGroup
module: Core Video
---

# CVMetalTexture

*API Collection*

A texture-based image buffer that supplies source image data for use with the Metal framework.

## Overview

A Core Video Metal Texture is a texture-based image buffer that supplies source image data for use with the Metal framework.

## Topics

### Inspecting Textures

- [`CVMetalTextureGetTexture(_:)`](cvmetaltexturegettexture(__)~f03d74.md) — Returns the Metal texture object for the image buffer.
- [`CVMetalTextureGetCleanTexCoords(_:_:_:_:_:)`](cvmetaltexturegetcleantexcoords(__________)~d931db.md) — Returns convenient normalized texture coordinates for the part of the image that should be displayed.
- [`CVMetalTextureIsFlipped(_:)`](cvmetaltextureisflipped(__)~8c6290.md) — Returns a Boolean value indicating whether the texture image is vertically flipped.
- [`CVMetalTextureGetTypeID()`](cvmetaltexturegettypeid().md) — Returns the Core Foundation type identifier for a CoreVideo Metal texture-based image buffer.

### Data Types

- [`CVMetalTexture`](cvmetaltexture.md) — A reference to a CoreVideo Metal texture-based image buffer.

## See Also

### Metal

- [CVMetalTextureCache](cvmetaltexturecache-q3j.md) — A cache used to create and manage Metal texture objects.
- [`CVMetalBufferCache`](cvmetalbuffercache.md) — A cache used to create and manage Metal buffer objects.
