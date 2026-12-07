---
title: "videoFieldMode"
path: /documentation/avfoundation/avplayeritemtrack/videofieldmode
url: https://developer.apple.com/documentation/avfoundation/avplayeritemtrack/videofieldmode
kind: property
module: AVFoundation
platforms: "macOS 10.10+"
---

# videoFieldMode

*Instance Property*

A mode that specifies the handling of video frames that contain multiple fields.

**Availability:** macOS 10.10+

```swift
nonisolated var videoFieldMode: String? { get set }
```

## Discussion

A value of `nil` indicates default processing of video frames. To deinterlace video fields, set this property value to [`AVPlayerItemTrackVideoFieldModeDeinterlaceFields`](../avplayeritemtrackvideofieldmodedeinterlacefields.md).

## See Also

### Configuring video properties

- [`currentVideoFrameRate`](currentvideoframerate.md) — The current frame rate of the video track as it plays.
- [`AVPlayerItemTrackVideoFieldModeDeinterlaceFields`](../avplayeritemtrackvideofieldmodedeinterlacefields.md) — A video field mode that requests deinterlacing of video fields.
