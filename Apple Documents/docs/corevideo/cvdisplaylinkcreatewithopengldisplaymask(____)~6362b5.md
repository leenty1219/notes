---
title: "CVDisplayLinkCreateWithOpenGLDisplayMask(_:_:)"
path: /documentation/corevideo/cvdisplaylinkcreatewithopengldisplaymask(_:_:)
url: https://developer.apple.com/documentation/corevideo/cvdisplaylinkcreatewithopengldisplaymask(_:_:)
kind: func
module: Core Video
platforms: "Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)"
---

# CVDisplayLinkCreateWithOpenGLDisplayMask(_:_:)

*Function*

Creates a display link from an OpenGL display mask.

**Availability:** Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)

```swift
func CVDisplayLinkCreateWithOpenGLDisplayMask(_ mask: CGOpenGLDisplayMask, _ displayLinkOut: UnsafeMutablePointer<CVDisplayLink?>) -> CVReturn
```

## Parameters

- `mask`: The OpenGL display mask describing the available displays.
- `displayLinkOut`: On output, `displayLinkOut` points to the newly created display link.

## Return Value

A Core Video result code. See [Core Video Constants](core-video-constants.md) for possible values.

## Discussion

Using this function avoids having to call the Core Graphics function `CGOpenGLDisplayMaskToDisplayID`.

## See Also

### Creating Display Links

- [`CVDisplayLinkCreateWithCGDisplay(_:_:)`](cvdisplaylinkcreatewithcgdisplay(____)~71f93d.md) — Creates a display link for a single display. *(deprecated)*
- [`CVDisplayLinkCreateWithCGDisplays(_:_:_:)`](cvdisplaylinkcreatewithcgdisplays(______)~a130e8.md) — Creates a display link for an array of displays. *(deprecated)*
- [`CVDisplayLinkCreateWithActiveCGDisplays(_:)`](cvdisplaylinkcreatewithactivecgdisplays(__)~c6bdfa.md) — Creates a display link capable of being used with all active displays. *(deprecated)*
