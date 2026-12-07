---
title: "renderIntoOpenGLBuffer:onScreen:forTime:"
path: /documentation/objectivec/nsobject-swift.class/renderintoopenglbuffer:onscreen:fortime:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/renderintoopenglbuffer:onscreen:fortime:
kind: method
module: Objective-C Runtime
platforms: "macOS 10.5+ (deprecated 10.9)"
---

# renderIntoOpenGLBuffer:onScreen:forTime:

*Instance Method*

Called for each frame to be sent to Messages. This method will not be called on the main thread.

**Availability:** macOS 10.5+ (deprecated 10.9)

```occ
- (BOOL) renderIntoOpenGLBuffer:(CVOpenGLBufferRef) buffer onScreen:(int *) screenInOut forTime:(CVTimeStamp *) timeStamp;
```

## Parameters

- `buffer`: The OpenGL buffer to fill. The receiver should call `CVOpenGLBufferAttach()`, then render.
- `screenInOut`: The recommended virtual screen number to pass to `CVOpenGLBufferAttach()` for maximum efficiency. The delegate may use a different screen number, but must write that value back into screenInOut before returning.
- `timeStamp`: The frame time for which the buffer should be rendered.

## Return Value

 Return `YES` if the buffer was successfully filled with new frame data. Return `NO` if nothing has changed or an error was encountered.
