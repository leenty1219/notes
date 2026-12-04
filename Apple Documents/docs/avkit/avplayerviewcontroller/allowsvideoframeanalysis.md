---
title: "allowsVideoFrameAnalysis"
path: /documentation/avkit/avplayerviewcontroller/allowsvideoframeanalysis
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller/allowsvideoframeanalysis
kind: property
module: AVKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 18.0+"
---

# allowsVideoFrameAnalysis

*Instance Property*

A Boolean value that indicates whether to perform video frame analysis.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 18.0+

```swift
var allowsVideoFrameAnalysis: Bool { get set }
```

## Discussion

If the value is `true`, a player view controller tries to find objects, text, and people when you pause media playback. If it finds an object, the user is able to interact with it using a long press to present a context menu.

The default value is `true`.

## See Also

### Configuring frame analysis

- [`toggleLookupAction`](togglelookupaction.md) — An action that enables the visual lookup interface.
- [`videoFrameAnalysisTypes`](videoframeanalysistypes.md) — The types of analysis a player view controller performs on a paused video frame.
- [`AVVideoFrameAnalysisType`](../avvideoframeanalysistype.md) — Constants that define the types of analysis a player view controller may perform on a paused video frame.
