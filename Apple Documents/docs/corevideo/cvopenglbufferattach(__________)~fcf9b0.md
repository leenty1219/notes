---
title: "CVOpenGLBufferAttach(_:_:_:_:_:)"
path: /documentation/corevideo/cvopenglbufferattach(_:_:_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvopenglbufferattach(_:_:_:_:_:)
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLBufferAttach(_:_:_:_:_:)

*Function*

Attaches an OpenGL context to a Core Video OpenGL buffer.

**Availability:** macOS 10.4+ (deprecated 10.14)

```swift
func CVOpenGLBufferAttach(_ openGLBuffer: CVOpenGLBuffer, _ cglContext: CGLContextObj, _ face: GLenum, _ level: GLint, _ screen: GLint) -> CVReturn
```

## Parameters

- `openGLBuffer`: The buffer you want to attach an OpenGL context to.
- `cglContext`: The OpenGL context you want to attach.
- `face`: The OpenGL face enumeration (`0` for non-cube maps.)
- `level`: The mipmap level for drawing in the OpenGL context. This value cannot exceed the maximum mipmap level for this buffer.
- `screen`: The virtual screen number you want to use for this context.

## Return Value

A Core Video result code. See [Core Video Constants](core-video-constants.md) for possible values.

## See Also

### Related Documentation

- [Core Video Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreVideo/CVProg_Intro/CVProg_Intro.html#//apple_ref/doc/uid/TP40001536)

### Functions

- [`CVOpenGLBufferCreate(_:_:_:_:_:)`](cvopenglbuffercreate(__________)~54cfc5.md) — Creates a new Core Video OpenGL buffer that can be used for OpenGL rendering purposes *(deprecated)*
- [`CVOpenGLBufferGetAttributes(_:)`](cvopenglbuffergetattributes(__)~b79f4a.md) — Obtains the attributes of a Core Video OpenGL buffer. *(deprecated)*
- [`CVOpenGLBufferGetTypeID()`](cvopenglbuffergettypeid().md) — Obtains the Core Foundation type ID for the OpenGL buffer type. *(deprecated)*
