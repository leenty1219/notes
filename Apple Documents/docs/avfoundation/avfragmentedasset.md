---
title: "AVFragmentedAsset"
path: /documentation/avfoundation/avfragmentedasset
url: https://developer.apple.com/documentation/avfoundation/avfragmentedasset
kind: class
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+"
---

# AVFragmentedAsset

*Class*

An asset with a duration that the system can extend without modifying its existing media data.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+

```swift
class AVFragmentedAsset
```

## Overview

By using an `mvex` box in their `moov` box, QuickTime movie files and MPEG-4 files can indicate that they accommodate additional fragments. To determine whether a fragmented asset can monitor the addition of fragments, check the value of its [`canContainFragments`](avasset/cancontainfragments.md) property.

Associate a fragmented asset with an instance of [`AVFragmentedAssetMinder`](avfragmentedassetminder.md) to know when the system appends new fragments. When it has an associated asset minder, [`AVFragmentedAssetTrack`](avfragmentedassettrack.md) posts [`AVAssetDurationDidChangeNotification`](avassetdurationdidchangenotification.md) notifications whenever it detects new fragments. It may also post [`AVAssetContainsFragmentsDidChangeNotification`](avassetcontainsfragmentsdidchangenotification.md) and [`AVAssetWasDefragmentedNotification`](avassetwasdefragmentednotification.md), as the documentation of those notifications explains.

## Topics

### Loading tracks

- [`tracks`](avpartialasyncproperty/tracks-9z3j9.md) — The tracks an asset contains.
- [`loadTrack(withTrackID:completionHandler:)`](avfragmentedasset/loadtrack(withtrackid_completionhandler_)~23e90d.md) — Loads a track that contains the specified identifier.
- [`loadTracks(withMediaType:completionHandler:)`](avfragmentedasset/loadtracks(withmediatype_completionhandler_)~81905a.md) — Loads tracks that contain media of a specified type.
- [`loadTracks(withMediaCharacteristic:completionHandler:)`](avfragmentedasset/loadtracks(withmediacharacteristic_completionhandler_)~507fa0.md) — Loads tracks that contain media of a specified characteristic.

### Accessing tracks

- [`tracks`](avfragmentedasset/tracks.md) — The tracks an asset contains. *(deprecated)*
- [`track(withTrackID:)`](avfragmentedasset/track(withtrackid_)~8a9e8c.md) — Returns a track that contains the specified identifier. *(deprecated)*
- [`tracks(withMediaType:)`](avfragmentedasset/tracks(withmediatype_)~338d90.md) — Returns tracks that present media of a specified type. *(deprecated)*
- [`tracks(withMediaCharacteristic:)`](avfragmentedasset/tracks(withmediacharacteristic_)~604357.md) — Returns tracks that present media of a specified characteristic. *(deprecated)*

### Initializers

- [`init(URL:options:)`](avfragmentedasset/init(url_options_)~0bae9d.md)

## Relationships

### Inherits From

- [`AVURLAsset`](avurlasset.md) — An asset that represents media at a local or remote URL.

### Conforms To

- [`AVAsynchronousKeyValueLoading`](avasynchronouskeyvalueloading.md) — A protocol that defines the interface to load media data asynchronously.
- [`AVContentKeyRecipient`](avcontentkeyrecipient.md) — A protocol for requiring decryption keys for media data.
- [`AVFragmentMinding`](avfragmentminding.md) — A protocol that defines whether an asset supports fragment minding.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSItemProviderReading`](../foundation/nsitemproviderreading.md) — The protocol for implementing a class to allow an item provider to create an instance of the class.
- [`NSItemProviderWriting`](../foundation/nsitemproviderwriting.md) — The protocol for implementing a class to allow an item provider to retrieve data from an instance of the class.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Fragmented assets

- [`AVFragmentedAssetTrack`](avfragmentedassettrack.md) — An object that provides the track-level interface to inspect a fragmented asset’s media tracks.
- [`AVFragmentedAssetMinder`](avfragmentedassetminder.md) — An object that periodically checks whether the system adds new fragments to a fragmented asset.
- [`AVFragmentMinding`](avfragmentminding.md) — A protocol that defines whether an asset supports fragment minding.
