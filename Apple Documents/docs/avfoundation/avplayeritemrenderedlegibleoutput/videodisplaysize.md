---
title: "videoDisplaySize"
path: /documentation/avfoundation/avplayeritemrenderedlegibleoutput/videodisplaysize
url: https://developer.apple.com/documentation/avfoundation/avplayeritemrenderedlegibleoutput/videodisplaysize
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+"
---

# videoDisplaySize

*Instance Property*

Set the video display size to use for rendering of pixel buffers.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+

```swift
var videoDisplaySize: CGSize { get set }
```

## Discussion

The output renders the pixel buffers according to the width and height of display area. If you set this property during the presentation time of a vended caption image, the output vends a new image rendered at the new size.

> **Important**
>
>  Attempting to set a video display size of [`zero`](../../corefoundation/cgsize/zero.md) results in the system throwing an exception.

## See Also

### Configuring an output

- [`advanceIntervalForDelegateInvocation`](advanceintervalfordelegateinvocation.md) — Permits advance invocation of the associated delegate, if any.
