---
title: "CVDisplayLinkStop(_:)"
path: /documentation/corevideo/cvdisplaylinkstop(_:)
url: https://developer.apple.com/documentation/corevideo/cvdisplaylinkstop(_:)
kind: func
module: Core Video
platforms: "Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)"
---

# CVDisplayLinkStop(_:)

*Function*

Stops a display link.

**Availability:** Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)

```swift
func CVDisplayLinkStop(_ displayLink: CVDisplayLink) -> CVReturn
```

## Parameters

- `displayLink`: The display link to be stopped.

## Return Value

A Core Video result code. See [Core Video Constants](core-video-constants.md) for possible values.

## Discussion

If the specified display link is already stopped, `CVDisplayLinkStop` returns an error.

In macOS 10.4 and later, the display link thread is automatically stopped if the user employs Fast User Switching. The display link is restarted when switching back to the original user.

## See Also

### Managing Display Links

- [`CVDisplayLinkStart(_:)`](cvdisplaylinkstart(__)~9cfee6.md) — Activates a display link. *(deprecated)*
