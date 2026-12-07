---
title: "CVOpenGLBufferCreate(_:_:_:_:_:)"
path: /documentation/corevideo/cvopenglbuffercreate(_:_:_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvopenglbuffercreate(_:_:_:_:_:)
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLBufferCreate(_:_:_:_:_:)

*Function*

Creates a new Core Video OpenGL buffer that can be used for OpenGL rendering purposes

**Availability:** macOS 10.4+ (deprecated 10.14)

```swift
func CVOpenGLBufferCreate(_ allocator: CFAllocator?, _ width: Int, _ height: Int, _ attributes: CFDictionary?, _ bufferOut: UnsafeMutablePointer<CVOpenGLBuffer?>) -> CVReturn
```

## Parameters

- `allocator`: The allocator to use to create the Core Video OpenGL buffer. Pass `NULL` to specify the default allocator.
- `width`: The width of the buffer in pixels.
- `height`: The height of the buffer in pixels.
- `attributes`: A Core Foundation dictionary containing other desired attributes of the buffer (texture target, internal format, max mipmap level, etc.). May be `NULL`. The following attribute values are assumed if you do not explicitly define them:

  - `kCVOpenGLBufferTarget` = `GL_TEXTURE_RECTANGLE_EXT`
- `kCVOpenGLBufferInternalFormat` = `GL_RGBA`
- `kCVOpenGLBufferMaximumMipmapLevel` = 0
- `bufferOut`: On output, `bufferOut` points to the newly created OpenGL buffer.

## Return Value

A Core Video result code. See [Core Video Constants](core-video-constants.md) for possible values.

## Discussion

## See Also

### Functions

- [`CVOpenGLBufferAttach(_:_:_:_:_:)`](cvopenglbufferattach(__________)~fcf9b0.md) — Attaches an OpenGL context to a Core Video OpenGL buffer. *(deprecated)*
- [`CVOpenGLBufferGetAttributes(_:)`](cvopenglbuffergetattributes(__)~b79f4a.md) — Obtains the attributes of a Core Video OpenGL buffer. *(deprecated)*
- [`CVOpenGLBufferGetTypeID()`](cvopenglbuffergettypeid().md) — Obtains the Core Foundation type ID for the OpenGL buffer type. *(deprecated)*
