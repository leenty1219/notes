---
title: "CVOpenGLBufferGetAttributes(_:)"
path: /documentation/corevideo/cvopenglbuffergetattributes(_:)
url: https://developer.apple.com/documentation/corevideo/cvopenglbuffergetattributes(_:)
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLBufferGetAttributes(_:)

*Function*

Obtains the attributes of a Core Video OpenGL buffer.

**Availability:** macOS 10.4+ (deprecated 10.14)

```swift
func CVOpenGLBufferGetAttributes(_ openGLBuffer: CVOpenGLBuffer) -> Unmanaged<CFDictionary>?
```

## Parameters

- `openGLBuffer`: The OpenGL buffer whose attributes you want to obtain.

## Return Value

A Core Foundation dictionary containing the OpenGL buffer attributes, or `NULL` if no attributes exist.

## See Also

### Functions

- [`CVOpenGLBufferCreate(_:_:_:_:_:)`](cvopenglbuffercreate(__________)~54cfc5.md) — Creates a new Core Video OpenGL buffer that can be used for OpenGL rendering purposes *(deprecated)*
- [`CVOpenGLBufferAttach(_:_:_:_:_:)`](cvopenglbufferattach(__________)~fcf9b0.md) — Attaches an OpenGL context to a Core Video OpenGL buffer. *(deprecated)*
- [`CVOpenGLBufferGetTypeID()`](cvopenglbuffergettypeid().md) — Obtains the Core Foundation type ID for the OpenGL buffer type. *(deprecated)*
