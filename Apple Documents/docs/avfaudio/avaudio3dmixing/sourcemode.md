---
title: "sourceMode"
path: /documentation/avfaudio/avaudio3dmixing/sourcemode
url: https://developer.apple.com/documentation/avfaudio/avaudio3dmixing/sourcemode
kind: property
module: AVFAudio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# sourceMode

*Instance Property*

The source mode for the input bus of the audio environment node.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
var sourceMode: AVAudio3DMixingSourceMode { get set }
```

## See Also

### Getting the 3D mixing parameters

- [`obstruction`](obstruction.md) — A value that simulates filtering of the direct path of sound due to an obstacle.
- [`occlusion`](occlusion.md) — A value that simulates filtering of the direct and reverb paths of sound due to an obstacle.
- [`position`](position.md) — The location of the source in the 3D environment.
- [`rate`](rate.md) — A value that changes the playback rate of the input signal.
- [`pointSourceInHeadMode`](pointsourceinheadmode.md) — The in-head mode for a point source.
- [`AVAudio3DMixingPointSourceInHeadMode`](../avaudio3dmixingpointsourceinheadmode.md) — The in-head modes for a point source.
- [`reverbBlend`](reverbblend.md) — A value that controls the blend of dry and reverb processed audio.
- [`AVAudio3DMixingSourceMode`](../avaudio3dmixingsourcemode.md) — The source modes for the input bus of the audio environment node.
