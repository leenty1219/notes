---
title: "position"
path: /documentation/avfaudio/avaudio3dmixing/position
url: https://developer.apple.com/documentation/avfaudio/avaudio3dmixing/position
kind: property
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# position

*Instance Property*

The location of the source in the 3D environment.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var position: AVAudio3DPoint { get set }
```

## Discussion

The system specifies the coordinates in meters. Only the [`AVAudioEnvironmentNode`](../avaudioenvironmentnode.md) class implements this property.

## See Also

### Getting the 3D mixing parameters

- [`obstruction`](obstruction.md) — A value that simulates filtering of the direct path of sound due to an obstacle.
- [`occlusion`](occlusion.md) — A value that simulates filtering of the direct and reverb paths of sound due to an obstacle.
- [`rate`](rate.md) — A value that changes the playback rate of the input signal.
- [`pointSourceInHeadMode`](pointsourceinheadmode.md) — The in-head mode for a point source.
- [`AVAudio3DMixingPointSourceInHeadMode`](../avaudio3dmixingpointsourceinheadmode.md) — The in-head modes for a point source.
- [`reverbBlend`](reverbblend.md) — A value that controls the blend of dry and reverb processed audio.
- [`sourceMode`](sourcemode.md) — The source mode for the input bus of the audio environment node.
- [`AVAudio3DMixingSourceMode`](../avaudio3dmixingsourcemode.md) — The source modes for the input bus of the audio environment node.
