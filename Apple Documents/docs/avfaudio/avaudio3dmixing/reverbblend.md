---
title: "reverbBlend"
path: /documentation/avfaudio/avaudio3dmixing/reverbblend
url: https://developer.apple.com/documentation/avfaudio/avaudio3dmixing/reverbblend
kind: property
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# reverbBlend

*Instance Property*

A value that controls the blend of dry and reverb processed audio.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var reverbBlend: Float { get set }
```

## Discussion

This property controls the amount of the source’s audio that the [`AVAudioEnvironmentNode`](../avaudioenvironmentnode.md) instance processes. A value of `0.5` results in an equal blend of dry and processed (wet) audio.

The default is `0.0`, and the range of valid values is `0.0` (completely dry) to `1.0` (completely wet). Only the [`AVAudioEnvironmentNode`](../avaudioenvironmentnode.md) class implements this property.

## See Also

### Getting the 3D mixing parameters

- [`obstruction`](obstruction.md) — A value that simulates filtering of the direct path of sound due to an obstacle.
- [`occlusion`](occlusion.md) — A value that simulates filtering of the direct and reverb paths of sound due to an obstacle.
- [`position`](position.md) — The location of the source in the 3D environment.
- [`rate`](rate.md) — A value that changes the playback rate of the input signal.
- [`pointSourceInHeadMode`](pointsourceinheadmode.md) — The in-head mode for a point source.
- [`AVAudio3DMixingPointSourceInHeadMode`](../avaudio3dmixingpointsourceinheadmode.md) — The in-head modes for a point source.
- [`sourceMode`](sourcemode.md) — The source mode for the input bus of the audio environment node.
- [`AVAudio3DMixingSourceMode`](../avaudio3dmixingsourcemode.md) — The source modes for the input bus of the audio environment node.
