---
title: "init(videoDisplay:)"
path: /documentation/avfoundation/avplayeritemrenderedlegibleoutput/init(videodisplay:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritemrenderedlegibleoutput/init(videodisplay:)
kind: init
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+"
---

# init(videoDisplay:)

*Initializer*

Creates a rendered legible output object.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+

```swift
init(videoDisplay videoDisplaySize: CGSize)
```

## Parameters

- `videoDisplaySize`: The size of the video display.

## Discussion

You can also choose to reset the [`videoDisplaySize`](videodisplaysize.md) value after initialization or during playback.

> **Important**
>
>  Attempting to set a video display size of [`zero`](../../corefoundation/cgsize/zero.md) results in the system throwing an exception.
