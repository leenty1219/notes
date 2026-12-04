---
title: "AVDisplayDynamicRange"
path: /documentation/avkit/avdisplaydynamicrange
url: https://developer.apple.com/documentation/avkit/avdisplaydynamicrange
kind: enum
module: AVKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+"
---

# AVDisplayDynamicRange

*Enumeration*

Describes how High Dynamic Range (HDR) video content renders.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+

```swift
enum AVDisplayDynamicRange
```

## Topics

### Creating a dynamic range

- [`init(rawValue:)`](avdisplaydynamicrange/init(rawvalue_)~856649.md)

### Dynamic ranges

- [`AVDisplayDynamicRange.automatic`](avdisplaydynamicrange/automatic.md) — Defines an automatic dynamic range. Indicates that the dynamic range will be set automatically.
- [`AVDisplayDynamicRange.standard`](avdisplaydynamicrange/standard.md) — Defines a standard dynamic range. Restricts the video content dynamic range to the standard range regardless of the actual range of the video content.
- [`AVDisplayDynamicRange.constrainedHigh`](avdisplaydynamicrange/constrainedhigh.md) — Defines a constrained high dynamic range. Allows for constrained High Dynamic Range (HDR) video content which is useful for mixing HDR and Standard Dynamic Range (SDR) content.
- [`AVDisplayDynamicRange.high`](avdisplaydynamicrange/high.md) — Defines a high dynamic range. Allows video content to use extended dynamic range if it has dynamic range content.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Display management

- [`AVDisplayManager`](avdisplaymanager.md) — A tvOS management object that controls whether a TV switches modes to match the video’s native mode.
