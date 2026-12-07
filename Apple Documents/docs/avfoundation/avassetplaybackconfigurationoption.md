---
title: "AVAssetPlaybackConfigurationOption"
path: /documentation/avfoundation/avassetplaybackconfigurationoption
url: https://developer.apple.com/documentation/avfoundation/avassetplaybackconfigurationoption
kind: struct
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AVAssetPlaybackConfigurationOption

*Structure*

A structure that defines playback configuration options for an asset.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct AVAssetPlaybackConfigurationOption
```

## Topics

### Configuration options

- [`stereoVideo`](avassetplaybackconfigurationoption/stereovideo.md) — An option that indicates whether the asset can render as stereo video.
- [`stereoMultiviewVideo`](avassetplaybackconfigurationoption/stereomultiviewvideo.md) — An option that indicates whether the asset is in a multiview compression format and can render as stereo video.
- [`spatialVideo`](avassetplaybackconfigurationoption/spatialvideo.md) — An option that indicates whether the asset can render as spatial video.
- [`appleImmersiveVideo`](avassetplaybackconfigurationoption/appleimmersivevideo.md) — Indicates whether the asset is Apple Immersive Video.
- [`nonRectilinearProjection`](avassetplaybackconfigurationoption/nonrectilinearprojection.md) — Indicates whether the asset calls for the use of a non-rectilinear projection for rendering video.

### Initializers

- [`init(rawValue:)`](avassetplaybackconfigurationoption/init(rawvalue_)~856649.md) — Creates a configuration option from its raw string value.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Utilities

- [`AVAssetPlaybackAssistant`](avassetplaybackassistant.md) — An object that provides playback information for an asset.
