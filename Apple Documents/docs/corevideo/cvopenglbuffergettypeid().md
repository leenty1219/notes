---
title: "CVOpenGLBufferGetTypeID()"
path: /documentation/corevideo/cvopenglbuffergettypeid()
url: https://developer.apple.com/documentation/corevideo/cvopenglbuffergettypeid()
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLBufferGetTypeID()

*Function*

Obtains the Core Foundation type ID for the OpenGL buffer type.

**Availability:** macOS 10.4+ (deprecated 10.14)

```swift
func CVOpenGLBufferGetTypeID() -> CFTypeID
```

## Return Value

The Core Foundation ID for this data type.

## See Also

### Functions

- [`CVOpenGLBufferCreate(_:_:_:_:_:)`](cvopenglbuffercreate(__________)~54cfc5.md) — Creates a new Core Video OpenGL buffer that can be used for OpenGL rendering purposes *(deprecated)*
- [`CVOpenGLBufferAttach(_:_:_:_:_:)`](cvopenglbufferattach(__________)~fcf9b0.md) — Attaches an OpenGL context to a Core Video OpenGL buffer. *(deprecated)*
- [`CVOpenGLBufferGetAttributes(_:)`](cvopenglbuffergetattributes(__)~b79f4a.md) — Obtains the attributes of a Core Video OpenGL buffer. *(deprecated)*
