---
title: "AVAudioEnvironmentOutputType"
path: /documentation/avfaudio/avaudioenvironmentoutputtype
url: https://developer.apple.com/documentation/avfaudio/avaudioenvironmentoutputtype
kind: enum
module: AVFAudio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# AVAudioEnvironmentOutputType

*Enumeration*

The output types for using with the automatic 3D mixing rendering algorithm.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
enum AVAudioEnvironmentOutputType
```

## Overview

The output type determines the rendering method for any input bus using [`AVAudio3DMixingRenderingAlgorithm.auto`](avaudio3dmixingrenderingalgorithm/auto.md). To configure the output type, set [`outputType`](avaudioenvironmentnode/outputtype.md) on [`AVAudioEnvironmentNode`](avaudioenvironmentnode.md).

## Topics

### Creating an output type

- [`init(rawValue:)`](avaudioenvironmentoutputtype/init(rawvalue_)~856649.md)

### Choosing an output type

- [`AVAudioEnvironmentOutputType.auto`](avaudioenvironmentoutputtype/auto.md) — Automatically detects the playback route and picks the correct output.
- [`AVAudioEnvironmentOutputType.headphones`](avaudioenvironmentoutputtype/headphones.md) — Renders the audio output for headphones.
- [`AVAudioEnvironmentOutputType.builtInSpeakers`](avaudioenvironmentoutputtype/builtinspeakers.md) — Renders the audio output for built-in speakers on the current hardware.
- [`AVAudioEnvironmentOutputType.externalSpeakers`](avaudioenvironmentoutputtype/externalspeakers.md) — Renders the audio output for external speakers according to the audio environment node’s output channel layout.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring the output

- [`outputVolume`](avaudioenvironmentnode/outputvolume.md) — The mixer’s output volume.
- [`outputType`](avaudioenvironmentnode/outputtype.md) — The type of output hardware.
