---
title: "CVDisplayLinkCreateWithCGDisplay(_:_:)"
path: /documentation/corevideo/cvdisplaylinkcreatewithcgdisplay(_:_:)
url: https://developer.apple.com/documentation/corevideo/cvdisplaylinkcreatewithcgdisplay(_:_:)
kind: func
module: Core Video
platforms: "Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)"
---

# CVDisplayLinkCreateWithCGDisplay(_:_:)

*Function*

Creates a display link for a single display.

**Availability:** Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)

```swift
func CVDisplayLinkCreateWithCGDisplay(_ displayID: CGDirectDisplayID, _ displayLinkOut: UnsafeMutablePointer<CVDisplayLink?>) -> CVReturn
```

## Parameters

- `displayID`: The Core Graphics ID of the target display.
- `displayLinkOut`: On output, `displayLinkOut` points to the newly created display link.

## Return Value

A Core Video result code. See [Core Video Constants](core-video-constants.md) for possible values.

## Discussion

Use this call to create a display link for a single display. For more information on the display identifier type, see [`CGDirectDisplayID`](../coregraphics/cgdirectdisplayid.md).

## See Also

### Creating Display Links

- [`CVDisplayLinkCreateWithCGDisplays(_:_:_:)`](cvdisplaylinkcreatewithcgdisplays(______)~a130e8.md) — Creates a display link for an array of displays. *(deprecated)*
- [`CVDisplayLinkCreateWithActiveCGDisplays(_:)`](cvdisplaylinkcreatewithactivecgdisplays(__)~c6bdfa.md) — Creates a display link capable of being used with all active displays. *(deprecated)*
- [`CVDisplayLinkCreateWithOpenGLDisplayMask(_:_:)`](cvdisplaylinkcreatewithopengldisplaymask(____)~6362b5.md) — Creates a display link from an OpenGL display mask. *(deprecated)*
