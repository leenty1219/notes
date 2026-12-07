---
title: "AVFragmentedAssetTrack"
path: /documentation/avfoundation/avfragmentedassettrack
url: https://developer.apple.com/documentation/avfoundation/avfragmentedassettrack
kind: class
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+"
---

# AVFragmentedAssetTrack

*Class*

An object that provides the track-level interface to inspect a fragmented asset’s media tracks.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+

```swift
class AVFragmentedAssetTrack
```

## Overview

This class subclasses [`AVAssetTrack`](avassettrack.md). It has no methods or properties of its own.

## Relationships

### Inherits From

- [`AVAssetTrack`](avassettrack.md) — An object that models a track of media that an asset contains.

### Conforms To

- [`AVAsynchronousKeyValueLoading`](avasynchronouskeyvalueloading.md) — A protocol that defines the interface to load media data asynchronously.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Fragmented assets

- [`AVFragmentedAsset`](avfragmentedasset.md) — An asset with a duration that the system can extend without modifying its existing media data.
- [`AVFragmentedAssetMinder`](avfragmentedassetminder.md) — An object that periodically checks whether the system adds new fragments to a fragmented asset.
- [`AVFragmentMinding`](avfragmentminding.md) — A protocol that defines whether an asset supports fragment minding.
