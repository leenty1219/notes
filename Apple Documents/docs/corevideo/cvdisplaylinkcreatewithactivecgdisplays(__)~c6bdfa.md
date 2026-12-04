---
title: "CVDisplayLinkCreateWithActiveCGDisplays(_:)"
path: /documentation/corevideo/cvdisplaylinkcreatewithactivecgdisplays(_:)
url: https://developer.apple.com/documentation/corevideo/cvdisplaylinkcreatewithactivecgdisplays(_:)
kind: func
module: Core Video
platforms: "Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)"
---

# CVDisplayLinkCreateWithActiveCGDisplays(_:)

*Function*

Creates a display link capable of being used with all active displays.

**Availability:** Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)

```swift
func CVDisplayLinkCreateWithActiveCGDisplays(_ displayLinkOut: UnsafeMutablePointer<CVDisplayLink?>) -> CVReturn
```

## Parameters

- `displayLinkOut`: On output, `displayLinkOut` points to the newly created display link.

## Return Value

A Core Video result code. See [Core Video Constants](core-video-constants.md) for possible values.

## Discussion

`CVDisplayLinkCreateWithActiveCGDisplays` determines the displays actively used by the host computer and creates a display link compatible with all of them. For most applications, calling this function is the most convenient way to create a display link. After creation, you can assign the display link to any active display by calling the [`CVDisplayLinkSetCurrentCGDisplay(_:_:)`](cvdisplaylinksetcurrentcgdisplay(____)~8a2993.md) function.

## See Also

### Creating Display Links

- [`CVDisplayLinkCreateWithCGDisplay(_:_:)`](cvdisplaylinkcreatewithcgdisplay(____)~71f93d.md) — Creates a display link for a single display. *(deprecated)*
- [`CVDisplayLinkCreateWithCGDisplays(_:_:_:)`](cvdisplaylinkcreatewithcgdisplays(______)~a130e8.md) — Creates a display link for an array of displays. *(deprecated)*
- [`CVDisplayLinkCreateWithOpenGLDisplayMask(_:_:)`](cvdisplaylinkcreatewithopengldisplaymask(____)~6362b5.md) — Creates a display link from an OpenGL display mask. *(deprecated)*
