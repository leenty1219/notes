---
title: "captionSceneChanges(in:)"
path: /documentation/avfoundation/avcaptionrenderer/captionscenechanges(in:)
url: https://developer.apple.com/documentation/avfoundation/avcaptionrenderer/captionscenechanges(in:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# captionSceneChanges(in:)

*Instance Method*

Determine render time ranges within an enclosing time range to account for visual changes among captions.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
func captionSceneChanges(in consideredTimeRange: CMTimeRange) -> [AVCaptionRenderer.Scene]
```

## Parameters

- `consideredTimeRange`: The time range to consider for rendering.

## Return Value

An array of render scenes for the time range, or an empty array if there are none.

## See Also

### Determining scene changes

- [`AVCaptionRenderer.Scene`](scene.md) — An object that holds a time range and an associated state which indicates when the renderer draws output.
