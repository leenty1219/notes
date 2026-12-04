---
title: "CVDisplayLinkCreateWithCGDisplays(_:_:_:)"
path: /documentation/corevideo/cvdisplaylinkcreatewithcgdisplays(_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvdisplaylinkcreatewithcgdisplays(_:_:_:)
kind: func
module: Core Video
platforms: "Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)"
---

# CVDisplayLinkCreateWithCGDisplays(_:_:_:)

*Function*

Creates a display link for an array of displays.

**Availability:** Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)

```swift
func CVDisplayLinkCreateWithCGDisplays(_ displayArray: UnsafeMutablePointer<CGDirectDisplayID>, _ count: CFIndex, _ displayLinkOut: UnsafeMutablePointer<CVDisplayLink?>) -> CVReturn
```

## Parameters

- `displayArray`: A pointer to an array of Core Graphics display IDs representing all the active monitors you want to use with this display link.
- `count`: The number of displays in the display array.
- `displayLinkOut`: On output, `displayLinkOut` points to the newly created display link.

## Return Value

A Core Video result code. See [Core Video Constants](core-video-constants.md) for possible values.

## Discussion

Use this call to create a display link for a set of displays identified by the Core Graphics display IDs. For more information on the display identifier type, see [`CGDirectDisplayID`](../coregraphics/cgdirectdisplayid.md).

## See Also

### Creating Display Links

- [`CVDisplayLinkCreateWithCGDisplay(_:_:)`](cvdisplaylinkcreatewithcgdisplay(____)~71f93d.md) — Creates a display link for a single display. *(deprecated)*
- [`CVDisplayLinkCreateWithActiveCGDisplays(_:)`](cvdisplaylinkcreatewithactivecgdisplays(__)~c6bdfa.md) — Creates a display link capable of being used with all active displays. *(deprecated)*
- [`CVDisplayLinkCreateWithOpenGLDisplayMask(_:_:)`](cvdisplaylinkcreatewithopengldisplaymask(____)~6362b5.md) — Creates a display link from an OpenGL display mask. *(deprecated)*
