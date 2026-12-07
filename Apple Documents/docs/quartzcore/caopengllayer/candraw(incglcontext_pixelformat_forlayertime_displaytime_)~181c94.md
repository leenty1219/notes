---
title: "canDraw(inCGLContext:pixelFormat:forLayerTime:displayTime:)"
path: /documentation/quartzcore/caopengllayer/candraw(incglcontext:pixelformat:forlayertime:displaytime:)
url: https://developer.apple.com/documentation/quartzcore/caopengllayer/candraw(incglcontext:pixelformat:forlayertime:displaytime:)
kind: method
module: Core Animation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.14)"
---

# canDraw(inCGLContext:pixelFormat:forLayerTime:displayTime:)

*Instance Method*

Returns whether the receiver should draw OpenGL content for the specified time.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.14)

```swift
func canDraw(inCGLContext ctx: CGLContextObj, pixelFormat pf: CGLPixelFormatObj, forLayerTime t: CFTimeInterval, displayTime ts: UnsafePointer<CVTimeStamp>?) -> Bool
```

## Parameters

- `ctx`: The `CGLContextObj` in to which the OpenGL content would be drawn.
- `pf`: The pixel format used when the `glContext` was created.
- `t`: The current layer time.
- `ts`: The display timestamp associated with `timeInterval`. Can be `null`.

## Return Value

[`true`](../../swift/true.md) if the receiver should render OpenGL content, [`false`](../../swift/false.md) otherwise.

## Discussion

This method is called before attempting to render the frame for the layer time specified by `timeInterval`. If the method returns [`false`](../../swift/false.md), the frame is skipped. The default implementation always returns [`true`](../../swift/true.md).

## See Also

### Drawing Layer Content

- [`isAsynchronous`](isasynchronous.md) — Determines when the contents of the layer are updated. *(deprecated)*
- [`draw(inCGLContext:pixelFormat:forLayerTime:displayTime:)`](draw(incglcontext_pixelformat_forlayertime_displaytime_)~f20fb9.md) — Draws the OpenGL content for the specified time. *(deprecated)*
