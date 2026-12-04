---
title: "CVDisplayLinkStart(_:)"
path: /documentation/corevideo/cvdisplaylinkstart(_:)
url: https://developer.apple.com/documentation/corevideo/cvdisplaylinkstart(_:)
kind: func
module: Core Video
platforms: "Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)"
---

# CVDisplayLinkStart(_:)

*Function*

Activates a display link.

**Availability:** Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)

```swift
func CVDisplayLinkStart(_ displayLink: CVDisplayLink) -> CVReturn
```

## Parameters

- `displayLink`: The display link to be activated.

## Return Value

A Core Video result code. See[Core Video Constants](core-video-constants.md) for possible values.

## Discussion

Calling this function starts the display link thread, which then periodically calls back to your application to request that you display frames. If the specified display link is already running, `CVDisplayLinkStart` returns an error.

## See Also

### Managing Display Links

- [`CVDisplayLinkStop(_:)`](cvdisplaylinkstop(__)~910478.md) — Stops a display link. *(deprecated)*
