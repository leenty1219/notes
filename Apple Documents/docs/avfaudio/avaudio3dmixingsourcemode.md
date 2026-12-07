---
title: "AVAudio3DMixingSourceMode"
path: /documentation/avfaudio/avaudio3dmixingsourcemode
url: https://developer.apple.com/documentation/avfaudio/avaudio3dmixingsourcemode
kind: enum
module: AVFAudio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# AVAudio3DMixingSourceMode

*Enumeration*

The source modes for the input bus of the audio environment node.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
enum AVAudio3DMixingSourceMode
```

## Overview

The source mode determines how the individual channels of an input bus distribute in space.

## Topics

### Creating a source mode

- [`init(rawValue:)`](avaudio3dmixingsourcemode/init(rawvalue_)~856649.md)

### Choosing a source mode

- [`AVAudio3DMixingSourceMode.spatializeIfMono`](avaudio3dmixingsourcemode/spatializeifmono.md) — A mono input bus that renders as a point source at the location of the source node.
- [`AVAudio3DMixingSourceMode.bypass`](avaudio3dmixingsourcemode/bypass.md) — A mode that does no spatial rendering.
- [`AVAudio3DMixingSourceMode.pointSource`](avaudio3dmixingsourcemode/pointsource.md) — All channels of the bus render as a single source at the location of the source node.
- [`AVAudio3DMixingSourceMode.ambienceBed`](avaudio3dmixingsourcemode/ambiencebed.md) — The input channels spread around the listener as far-field sources that anchor to global space.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the 3D mixing parameters

- [`obstruction`](avaudio3dmixing/obstruction.md) — A value that simulates filtering of the direct path of sound due to an obstacle.
- [`occlusion`](avaudio3dmixing/occlusion.md) — A value that simulates filtering of the direct and reverb paths of sound due to an obstacle.
- [`position`](avaudio3dmixing/position.md) — The location of the source in the 3D environment.
- [`rate`](avaudio3dmixing/rate.md) — A value that changes the playback rate of the input signal.
- [`pointSourceInHeadMode`](avaudio3dmixing/pointsourceinheadmode.md) — The in-head mode for a point source.
- [`AVAudio3DMixingPointSourceInHeadMode`](avaudio3dmixingpointsourceinheadmode.md) — The in-head modes for a point source.
- [`reverbBlend`](avaudio3dmixing/reverbblend.md) — A value that controls the blend of dry and reverb processed audio.
- [`sourceMode`](avaudio3dmixing/sourcemode.md) — The source mode for the input bus of the audio environment node.
