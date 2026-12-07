---
title: "AVAssetTrackGroupOutputHandling"
path: /documentation/avfoundation/avassettrackgroupoutputhandling
url: https://developer.apple.com/documentation/avfoundation/avassettrackgroupoutputhandling
kind: struct
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVAssetTrackGroupOutputHandling

*Structure*

A type that specifies policies for how an export session processes alternate tracks in a track group.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
struct AVAssetTrackGroupOutputHandling
```

## Topics

### Policies

- [`preserveAlternateTracks`](avassettrackgroupoutputhandling/preservealternatetracks.md) — A policy that passes through alternate audio tracks from the source asset during export.

### Initializers

- [`init(rawValue:)`](avassettrackgroupoutputhandling/init(rawvalue_)~856649.md) — Creates track group output handling structure with a raw value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Configuring track groups

- [`audioTrackGroupHandling`](avassetexportsession/audiotrackgrouphandling.md) — A policy that defines how the session exports alternate audio tracks.
