---
title: "AVInterstitialTimeRange"
path: /documentation/avkit/avinterstitialtimerange
url: https://developer.apple.com/documentation/avkit/avinterstitialtimerange
kind: class
module: AVKit
platforms: "iOS 16.0+, iPadOS 16.0+, tvOS 9.0+, visionOS 1.0+"
---

# AVInterstitialTimeRange

*Class*

A time range in an audiovisual presentation for content with an interstitial designation, such as advertisements or legal notices.

**Availability:** iOS 16.0+, iPadOS 16.0+, tvOS 9.0+, visionOS 1.0+

```swift
class AVInterstitialTimeRange
```

## Mentioned in

- [Working with interstitial content](working-with-interstitial-content.md)

## Overview

When you associate interstitial time ranges with an [`AVPlayerItem`](../avfoundation/avplayeritem.md) you present with an [`AVPlayerViewController`](avplayerviewcontroller.md), you can customize or restrict the presentation of interstitial content. For example, you can allow the user to skip advertisements or prohibit skipping of a legal notice.

## Topics

### Creating an interstitial time range

- [`init(timeRange:)`](avinterstitialtimerange/init(timerange_)~25e76c.md) — Initializes an interstitial time range object with the specified time range.

### Inspecting an interstitial time range

- [`timeRange`](avinterstitialtimerange/timerange.md) — The time range identified as interstitial content.

### Initializers

- [`init(coder:)`](avinterstitialtimerange/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Interstitials and markers

- [Working with interstitial content](working-with-interstitial-content.md) — Present additional content alongside your main media presentation using HTTP Live Streaming support.
- [Presenting navigation markers](presenting-navigation-markers.md) — Present navigation markers in the Chapters panel to help users quickly navigate your content.
- [`AVNavigationMarkersGroup`](avnavigationmarkersgroup.md) — A set of markers for navigating playback of an audiovisual presentation.
