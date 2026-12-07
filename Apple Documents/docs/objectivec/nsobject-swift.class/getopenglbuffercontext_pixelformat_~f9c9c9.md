---
title: "getOpenGLBufferContext:pixelFormat:"
path: /documentation/objectivec/nsobject-swift.class/getopenglbuffercontext:pixelformat:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/getopenglbuffercontext:pixelformat:
kind: method
module: Objective-C Runtime
platforms: "macOS 10.5+ (deprecated 10.9)"
---

# getOpenGLBufferContext:pixelFormat:

*Instance Method*

**Availability:** macOS 10.5+ (deprecated 10.9)

```occ
- (void) getOpenGLBufferContext:(CGLContextObj*) contextOut pixelFormat:(CGLPixelFormatObj*) pixelFormatOut;
```

## Parameters

- `contextOut`: The OpenGL context to be used for the CVOpenGLBufferRef instances passed to renderIntoOpenGLBuffer:onScreen:forTime:.
- `pixelFormatOut`: The OpenGL pixel format to be used for the CVOpenGLBufferRef instances passed to renderIntoOpenGLBuffer:onScreen:forTime:.

## Discussion

This method is optional. Called once after setVideoDataSource:, if implemented.
