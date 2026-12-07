---
title: "AVVideoCompositionInstruction.Configuration"
path: /documentation/avfoundation/avvideocompositioninstruction-swift.class/configuration
url: https://developer.apple.com/documentation/avfoundation/avvideocompositioninstruction-swift.class/configuration
kind: struct
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# AVVideoCompositionInstruction.Configuration

*Structure*

Configurable properties for initializing a new AVVideoCompositionInstruction instance.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
struct Configuration
```

## Topics

### Creating a configuration

- [`init(backgroundColor:enablePostProcessing:layerInstructions:requiredSourceSampleDataTrackIDs:timeRange:)`](configuration/init(backgroundcolor_enablepostprocessing_layerinstructions_requiredsourcesampledatatrackids_timerange_)~5e7f41.md)

### Inspecting the configuration

- [`backgroundColor`](configuration/backgroundcolor.md) — The background color of the composition.
- [`enablePostProcessing`](configuration/enablepostprocessing.md) — A Boolean value that indicates whether the composition enables post-processing.
- [`layerInstructions`](configuration/layerinstructions.md) — Instructions that specify how to layer and compose video frames from source tracks.
- [`requiredSourceSampleDataTrackIDs`](configuration/requiredsourcesampledatatrackids.md) — The identifiers of source sample data tracks that the compositor requires to compose frames for the instruction.
- [`timeRange`](configuration/timerange.md) — The time range to which the instruction applies.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating an instruction

- [`init(configuration:)`](init(configuration_)~7890ba.md) — Initialize an AVVideoCompositionInstruction with a configuration.
