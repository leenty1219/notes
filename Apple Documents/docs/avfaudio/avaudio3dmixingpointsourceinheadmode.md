---
title: "AVAudio3DMixingPointSourceInHeadMode"
path: /documentation/avfaudio/avaudio3dmixingpointsourceinheadmode
url: https://developer.apple.com/documentation/avfaudio/avaudio3dmixingpointsourceinheadmode
kind: enum
module: AVFAudio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# AVAudio3DMixingPointSourceInHeadMode

*Enumeration*

The in-head modes for a point source.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
enum AVAudio3DMixingPointSourceInHeadMode
```

## Overview

The in-head mode that determines what happens when a [`AVAudio3DMixingSourceMode.pointSource`](avaudio3dmixingsourcemode/pointsource.md) moves inside the head of the listener. The in-head mode applies when using the [`AVAudio3DMixingRenderingAlgorithm.auto`](avaudio3dmixingrenderingalgorithm/auto.md) rendering algorithm.

## Topics

### Creating an in-head mode

- [`init(rawValue:)`](avaudio3dmixingpointsourceinheadmode/init(rawvalue_)~856649.md)

### Choosing an in-head mode

- [`AVAudio3DMixingPointSourceInHeadMode.mono`](avaudio3dmixingpointsourceinheadmode/mono.md) — The point source remains a single mono source inside the head of the listener regardless of the channels it consists of.
- [`AVAudio3DMixingPointSourceInHeadMode.bypass`](avaudio3dmixingpointsourceinheadmode/bypass.md) — The point source distributes into each output channel inside the head of the listener.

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
- [`reverbBlend`](avaudio3dmixing/reverbblend.md) — A value that controls the blend of dry and reverb processed audio.
- [`sourceMode`](avaudio3dmixing/sourcemode.md) — The source mode for the input bus of the audio environment node.
- [`AVAudio3DMixingSourceMode`](avaudio3dmixingsourcemode.md) — The source modes for the input bus of the audio environment node.
