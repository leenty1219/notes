---
title: "isAsynchronous"
path: /documentation/quartzcore/caopengllayer/isasynchronous
url: https://developer.apple.com/documentation/quartzcore/caopengllayer/isasynchronous
kind: property
module: Core Animation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.14)"
---

# isAsynchronous

*Instance Property*

Determines when the contents of the layer are updated.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.14)

```swift
var isAsynchronous: Bool { get set }
```

## Discussion

If [`false`](../../swift/false.md), the contents of the layer are updated only in response to receiving a [`setNeedsDisplay()`](../calayer/setneedsdisplay().md) message. When [`true`](../../swift/true.md), the receiver’s [`canDraw(inCGLContext:pixelFormat:forLayerTime:displayTime:)`](candraw(incglcontext_pixelformat_forlayertime_displaytime_)~181c94.md) is called periodically to determine if the OpenGL content should be updated.

## See Also

### Related Documentation

- [Core Animation Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreAnimation_guide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004514)

### Drawing Layer Content

- [`canDraw(inCGLContext:pixelFormat:forLayerTime:displayTime:)`](candraw(incglcontext_pixelformat_forlayertime_displaytime_)~181c94.md) — Returns whether the receiver should draw OpenGL content for the specified time. *(deprecated)*
- [`draw(inCGLContext:pixelFormat:forLayerTime:displayTime:)`](draw(incglcontext_pixelformat_forlayertime_displaytime_)~f20fb9.md) — Draws the OpenGL content for the specified time. *(deprecated)*
