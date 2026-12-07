---
title: "obstruction"
path: /documentation/avfaudio/avaudio3dmixing/obstruction
url: https://developer.apple.com/documentation/avfaudio/avaudio3dmixing/obstruction
kind: property
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# obstruction

*Instance Property*

A value that simulates filtering of the direct path of sound due to an obstacle.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var obstruction: Float { get set }
```

## Discussion

The value of `obstruction` is in decibels. The system blocks only the direct path of sound between the source and listener.

The default value is `0.0`, and the range of valid values is `-100` to `0`. Only the [`AVAudioEnvironmentNode`](../avaudioenvironmentnode.md) class implements this property.

## See Also

### Getting the 3D mixing parameters

- [`occlusion`](occlusion.md) — A value that simulates filtering of the direct and reverb paths of sound due to an obstacle.
- [`position`](position.md) — The location of the source in the 3D environment.
- [`rate`](rate.md) — A value that changes the playback rate of the input signal.
- [`pointSourceInHeadMode`](pointsourceinheadmode.md) — The in-head mode for a point source.
- [`AVAudio3DMixingPointSourceInHeadMode`](../avaudio3dmixingpointsourceinheadmode.md) — The in-head modes for a point source.
- [`reverbBlend`](reverbblend.md) — A value that controls the blend of dry and reverb processed audio.
- [`sourceMode`](sourcemode.md) — The source mode for the input bus of the audio environment node.
- [`AVAudio3DMixingSourceMode`](../avaudio3dmixingsourcemode.md) — The source modes for the input bus of the audio environment node.
