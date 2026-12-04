---
title: "isMuted"
path: /documentation/avfoundation/avsamplebufferaudiorenderer/ismuted
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferaudiorenderer/ismuted
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# isMuted

*Instance Property*

A Boolean value that indicates whether audio for the renderer is in a muted state.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var isMuted: Bool { get set }
```

## Discussion

This property only affects muting the renderer instance and not the device.

## See Also

### Managing audio output

- [`volume`](volume.md) — The current audio volume for the audio renderer.
- [`audioOutputDeviceUniqueID`](audiooutputdeviceuniqueid.md) — The unique identifier of the output device used to play audio.
