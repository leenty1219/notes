---
title: "renderIntoPixelBuffer:forTime:"
path: /documentation/objectivec/nsobject-swift.class/renderintopixelbuffer:fortime:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/renderintopixelbuffer:fortime:
kind: method
module: Objective-C Runtime
platforms: "macOS 10.5+ (deprecated 10.9)"
---

# renderIntoPixelBuffer:forTime:

*Instance Method*

**Availability:** macOS 10.5+ (deprecated 10.9)

```occ
- (BOOL) renderIntoPixelBuffer:(CVPixelBufferRef) buffer forTime:(CVTimeStamp *) timeStamp;
```

## Parameters

- `buffer`: The pixel buffer to fill. The dimensions can vary: use CVPixelBufferGetWidth() and CVPixelBufferGetHeight() every time.
- `timeStamp`: The frame time for which the buffer should be rendered.

## Return Value

Return YES if the buffer was successfully filled with new frame data. Return NO if nothing has changed or an error was encountered.

## Discussion

Called for each frame to be sent to Messages. This method will not be called on the main thread.
