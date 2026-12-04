---
title: "volume"
path: /documentation/avfoundation/avsamplebufferaudiorenderer/volume
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferaudiorenderer/volume
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# volume

*Instance Property*

The current audio volume for the audio renderer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var volume: Float { get set }
```

## Discussion

Use this property for frequent vloume changes; for example, a volume knob or fader. A value of `0.0` silences all audio while a value of `1.0` plays all audio at full volume.

## See Also

### Managing audio output

- [`isMuted`](ismuted.md) — A Boolean value that indicates whether audio for the renderer is in a muted state.
- [`audioOutputDeviceUniqueID`](audiooutputdeviceuniqueid.md) — The unique identifier of the output device used to play audio.
