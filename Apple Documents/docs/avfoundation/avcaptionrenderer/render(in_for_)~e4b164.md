---
title: "render(in:for:)"
path: /documentation/avfoundation/avcaptionrenderer/render(in:for:)
url: https://developer.apple.com/documentation/avfoundation/avcaptionrenderer/render(in:for:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# render(in:for:)

*Instance Method*

Draw the captions for the time you specify.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
func render(in ctx: CGContext, for time: CMTime)
```

## Parameters

- `ctx`: The drawing content.
- `time`: The time value for which the system draws the captions.
