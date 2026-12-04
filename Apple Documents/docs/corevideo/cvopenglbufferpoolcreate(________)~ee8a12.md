---
title: "CVOpenGLBufferPoolCreate(_:_:_:_:)"
path: /documentation/corevideo/cvopenglbufferpoolcreate(_:_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvopenglbufferpoolcreate(_:_:_:_:)
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLBufferPoolCreate(_:_:_:_:)

*Function*

Creates a new OpenGL buffer pool.

**Availability:** macOS 10.4+ (deprecated 10.14)

```swift
func CVOpenGLBufferPoolCreate(_ allocator: CFAllocator?, _ poolAttributes: CFDictionary?, _ openGLBufferAttributes: CFDictionary?, _ poolOut: UnsafeMutablePointer<CVOpenGLBufferPool?>) -> CVReturn
```

## Parameters

- `allocator`: The allocator to use for allocating this buffer pool. Pass `NULL` to specify the default allocator.
- `poolAttributes`: A Core Foundation dictionary containing the attributes to be used for the pool itself.
- `openGLBufferAttributes`: A Core Foundation dictionary containing the attributes to be used for creating new OpenGL buffers within the pool.
- `poolOut`: On output, `poolOut` points to the new OpenGL buffer pool.

## Return Value

A Core Video result code. See[Core Video Constants](core-video-constants.md) for possible values.

## See Also

### Functions

- [`CVOpenGLBufferPoolCreateOpenGLBuffer(_:_:_:)`](cvopenglbufferpoolcreateopenglbuffer(______)~641225.md) — Creates a new OpenGL buffer from an OpenGL buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolGetAttributes(_:)`](cvopenglbufferpoolgetattributes(__)~ff60a6.md) — Returns the pool attributes dictionary for an Open GL buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolGetOpenGLBufferAttributes(_:)`](cvopenglbufferpoolgetopenglbufferattributes(__)~a816cf.md) — Returns the attributes of OpenGL buffers that will be created from a buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolGetTypeID()`](cvopenglbufferpoolgettypeid().md) — Obtains the Core Foundation ID for the OpenGL buffer pool type. *(deprecated)*
