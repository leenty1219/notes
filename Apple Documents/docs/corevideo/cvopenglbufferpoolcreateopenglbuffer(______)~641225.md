---
title: "CVOpenGLBufferPoolCreateOpenGLBuffer(_:_:_:)"
path: /documentation/corevideo/cvopenglbufferpoolcreateopenglbuffer(_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvopenglbufferpoolcreateopenglbuffer(_:_:_:)
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLBufferPoolCreateOpenGLBuffer(_:_:_:)

*Function*

Creates a new OpenGL buffer from an OpenGL buffer pool.

**Availability:** macOS 10.4+ (deprecated 10.14)

```swift
func CVOpenGLBufferPoolCreateOpenGLBuffer(_ allocator: CFAllocator?, _ openGLBufferPool: CVOpenGLBufferPool, _ openGLBufferOut: UnsafeMutablePointer<CVOpenGLBuffer?>) -> CVReturn
```

## Parameters

- `allocator`: The allocator to use for creating the buffer.  May be `NULL` to specify the default allocator.
- `openGLBufferPool`: The OpenGL buffer pool that should create the new OpenGL buffer.
- `openGLBufferOut`: On output, `OpenGLBufferOut` points to the new OpenGL buffer.

## Return Value

A Core Video result code. See [Core Video Constants](core-video-constants.md) for possible values.

## Discussion

The function creates a new OpenGL buffer using the OpenGL buffer attributes specified in the [`CVOpenGLBufferPoolCreate(_:_:_:_:)`](cvopenglbufferpoolcreate(________)~ee8a12.md) call. This buffer has default attachments as specified in the `openGLBufferAttributes` parameter of [`CVOpenGLBufferPoolCreate(_:_:_:_:)`](cvopenglbufferpoolcreate(________)~ee8a12.md) (using either the `kCVBufferPropagatedAttachmentsKey` or `kCVBufferNonPropagatedAttachmentsKey` attributes).

## See Also

### Functions

- [`CVOpenGLBufferPoolCreate(_:_:_:_:)`](cvopenglbufferpoolcreate(________)~ee8a12.md) — Creates a new OpenGL buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolGetAttributes(_:)`](cvopenglbufferpoolgetattributes(__)~ff60a6.md) — Returns the pool attributes dictionary for an Open GL buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolGetOpenGLBufferAttributes(_:)`](cvopenglbufferpoolgetopenglbufferattributes(__)~a816cf.md) — Returns the attributes of OpenGL buffers that will be created from a buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolGetTypeID()`](cvopenglbufferpoolgettypeid().md) — Obtains the Core Foundation ID for the OpenGL buffer pool type. *(deprecated)*
