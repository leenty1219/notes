---
title: "AVVideoComposition.PerFrameHDRDisplayMetadataPolicy"
path: /documentation/avfoundation/avvideocomposition/perframehdrdisplaymetadatapolicy-swift.struct
url: https://developer.apple.com/documentation/avfoundation/avvideocomposition/perframehdrdisplaymetadatapolicy-swift.struct
kind: struct
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# AVVideoComposition.PerFrameHDRDisplayMetadataPolicy

*Structure*

A type that defines the policy for handling of per frame HDR metadata.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
struct PerFrameHDRDisplayMetadataPolicy
```

## Discussion

Use this type to specify what HDR display metadata to attach to the rendered frame.

## Topics

### Policies

- [`propagate`](perframehdrdisplaymetadatapolicy-swift.struct/propagate.md) — A policy that passes HDR metadata through, if present on the composed frame.
- [`generate`](perframehdrdisplaymetadatapolicy-swift.struct/generate.md) — A video composition may generate HDR metadata and attach it to the rendered frame.

### Initializers

- [`init(rawValue:)`](perframehdrdisplaymetadatapolicy-swift.struct/init(rawvalue_)~856649.md) — Creates a policy with a string value.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring HDR metadata

- [`perFrameHDRDisplayMetadataPolicy`](../avmutablevideocomposition/perframehdrdisplaymetadatapolicy.md) — Configures the policy for display of HDR display metadata on the rendered frame.
