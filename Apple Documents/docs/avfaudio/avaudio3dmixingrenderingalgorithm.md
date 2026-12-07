---
title: "AVAudio3DMixingRenderingAlgorithm"
path: /documentation/avfaudio/avaudio3dmixingrenderingalgorithm
url: https://developer.apple.com/documentation/avfaudio/avaudio3dmixingrenderingalgorithm
kind: enum
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# AVAudio3DMixingRenderingAlgorithm

*Enumeration*

The types of rendering algorithms available per input bus of the environment node.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
enum AVAudio3DMixingRenderingAlgorithm
```

## Overview

The rendering algorithms differ in quality and CPU cost. [`AVAudio3DMixingRenderingAlgorithm.equalPowerPanning`](avaudio3dmixingrenderingalgorithm/equalpowerpanning.md) is the simplest panning algorithm and the least expensive computationally.

When rendering to multichannel hardware, most of the rendering algorithms only render to channels 1 and 2, excluding [`AVAudio3DMixingRenderingAlgorithm.soundField`](avaudio3dmixingrenderingalgorithm/soundfield.md) and [`AVAudio3DMixingRenderingAlgorithm.auto`](avaudio3dmixingrenderingalgorithm/auto.md).

## Topics

### Creating a rendering algorithm

- [`init(rawValue:)`](avaudio3dmixingrenderingalgorithm/init(rawvalue_)~856649.md)

### Choosing a rendering algorithm

- [`AVAudio3DMixingRenderingAlgorithm.auto`](avaudio3dmixingrenderingalgorithm/auto.md) — Automatically selects the highest-quality rendering algorithm available for the current playback hardware.
- [`AVAudio3DMixingRenderingAlgorithm.equalPowerPanning`](avaudio3dmixingrenderingalgorithm/equalpowerpanning.md) — An algorithm that pans the data of the mixer bus into a stereo field.
- [`AVAudio3DMixingRenderingAlgorithm.HRTF`](avaudio3dmixingrenderingalgorithm/hrtf.md) — A high-quality algorithm that uses filtering to emulate 3D space in headphones.
- [`AVAudio3DMixingRenderingAlgorithm.HRTFHQ`](avaudio3dmixingrenderingalgorithm/hrtfhq.md) — A higher-quality head-related transfer function rendering algorithm.
- [`AVAudio3DMixingRenderingAlgorithm.soundField`](avaudio3dmixingrenderingalgorithm/soundfield.md) — An algorithm that renders to multichannel hardware.
- [`AVAudio3DMixingRenderingAlgorithm.sphericalHead`](avaudio3dmixingrenderingalgorithm/sphericalhead.md) — An algorithm that emulates 3D space in headphones by simulating interaural time delays and other spatial cues.
- [`AVAudio3DMixingRenderingAlgorithm.stereoPassThrough`](avaudio3dmixingrenderingalgorithm/stereopassthrough.md) — An algorithm to use when the source data doesn’t need localization.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Choosing a rendering algorithm

- [`renderingAlgorithm`](avaudio3dmixing/renderingalgorithm.md) — The type of rendering algorithm the mixer uses.
