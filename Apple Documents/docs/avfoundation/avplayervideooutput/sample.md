---
title: "AVPlayerVideoOutput.Sample"
path: /documentation/avfoundation/avplayervideooutput/sample
url: https://developer.apple.com/documentation/avfoundation/avplayervideooutput/sample
kind: struct
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AVPlayerVideoOutput.Sample

*Structure*

A video frame along with auxiliary information for display at the specified presentation time.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct Sample
```

## Topics

### Inspecting a sample

- [`activeConfiguration`](sample/activeconfiguration.md) — The active configuration that this sample was derived from.
- [`presentationTime`](sample/presentationtime.md) — A CMTime representing the true display deadline for this sample in terms of the corresponding AVPlayerItem’s timebase.
- [`taggedBuffers`](sample/taggedbuffers.md) — An array of CMTaggedBuffers containing the frame for the specified time.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing video data

- [`sample(forHostTime:)`](sample(forhosttime_)~06a81f.md) — Retrieves a video sample along with auxiliary information for display at the specified host time.
- [`taggedBuffers(forHostTime:)`](taggedbuffers(forhosttime_)~f3e90c.md) *(deprecated)*
- [`AVPlayerVideoOutput.Configuration`](configuration.md) — An object that provides configuration information for the related player item.
