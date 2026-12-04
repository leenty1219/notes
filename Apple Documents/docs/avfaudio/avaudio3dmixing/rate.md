---
title: "rate"
path: /documentation/avfaudio/avaudio3dmixing/rate
url: https://developer.apple.com/documentation/avfaudio/avaudio3dmixing/rate
kind: property
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# rate

*Instance Property*

A value that changes the playback rate of the input signal.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var rate: Float { get set }
```

## Discussion

A value of `2.0` results in the output audio playing one octave higher. A value of `0.5` results in the output audio playing one octave lower.

The default value is `1.0`, and the range of valid values is `0.5` to `2.0`. Only the [`AVAudioEnvironmentNode`](../avaudioenvironmentnode.md) class implements this property.

## See Also

### Getting the 3D mixing parameters

- [`obstruction`](obstruction.md) — A value that simulates filtering of the direct path of sound due to an obstacle.
- [`occlusion`](occlusion.md) — A value that simulates filtering of the direct and reverb paths of sound due to an obstacle.
- [`position`](position.md) — The location of the source in the 3D environment.
- [`pointSourceInHeadMode`](pointsourceinheadmode.md) — The in-head mode for a point source.
- [`AVAudio3DMixingPointSourceInHeadMode`](../avaudio3dmixingpointsourceinheadmode.md) — The in-head modes for a point source.
- [`reverbBlend`](reverbblend.md) — A value that controls the blend of dry and reverb processed audio.
- [`sourceMode`](sourcemode.md) — The source mode for the input bus of the audio environment node.
- [`AVAudio3DMixingSourceMode`](../avaudio3dmixingsourcemode.md) — The source modes for the input bus of the audio environment node.
