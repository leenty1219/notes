---
title: "CVOpenGLBufferPoolGetTypeID()"
path: /documentation/corevideo/cvopenglbufferpoolgettypeid()
url: https://developer.apple.com/documentation/corevideo/cvopenglbufferpoolgettypeid()
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLBufferPoolGetTypeID()

*Function*

Obtains the Core Foundation ID for the OpenGL buffer pool type.

**Availability:** macOS 10.4+ (deprecated 10.14)

```swift
func CVOpenGLBufferPoolGetTypeID() -> CFTypeID
```

## Return Value

The Core Foundation ID for this data type.

## See Also

### Functions

- [`CVOpenGLBufferPoolCreate(_:_:_:_:)`](cvopenglbufferpoolcreate(________)~ee8a12.md) — Creates a new OpenGL buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolCreateOpenGLBuffer(_:_:_:)`](cvopenglbufferpoolcreateopenglbuffer(______)~641225.md) — Creates a new OpenGL buffer from an OpenGL buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolGetAttributes(_:)`](cvopenglbufferpoolgetattributes(__)~ff60a6.md) — Returns the pool attributes dictionary for an Open GL buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolGetOpenGLBufferAttributes(_:)`](cvopenglbufferpoolgetopenglbufferattributes(__)~a816cf.md) — Returns the attributes of OpenGL buffers that will be created from a buffer pool. *(deprecated)*
