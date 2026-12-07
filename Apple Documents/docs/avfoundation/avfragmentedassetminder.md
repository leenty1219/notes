---
title: "AVFragmentedAssetMinder"
path: /documentation/avfoundation/avfragmentedassetminder
url: https://developer.apple.com/documentation/avfoundation/avfragmentedassetminder
kind: class
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+"
---

# AVFragmentedAssetMinder

*Class*

An object that periodically checks whether the system adds new fragments to a fragmented asset.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+

```swift
class AVFragmentedAssetMinder
```

## Topics

### Creating an asset minder

- [`init(asset:mindingInterval:)`](avfragmentedassetminder/init(asset_mindinginterval_)~780597.md) — Creates a fragmented asset minder that monitors the specified asset at the indicated minding interval.

### Configuring the minding interval

- [`mindingInterval`](avfragmentedassetminder/mindinginterval.md) — An interval that specifies when to perform a check for additional fragments.

### Inspecting a fragment asset

- [`assets`](avfragmentedassetminder/assets.md) — The minded array of fragmented assets.

### Adding and removing fragmented assets

- [`addFragmentedAsset(_:)`](avfragmentedassetminder/addfragmentedasset(__)~24e939.md) — Adds a fragmented asset to the array of minded assets.
- [`removeFragmentedAsset(_:)`](avfragmentedassetminder/removefragmentedasset(__)~748844.md) — Removes a fragmented asset from the array of minded assets.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVFragmentedMovieMinder`](avfragmentedmovieminder.md) — An object that checks whether a fragmented movie appends additional movie fragments.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Fragmented assets

- [`AVFragmentedAsset`](avfragmentedasset.md) — An asset with a duration that the system can extend without modifying its existing media data.
- [`AVFragmentedAssetTrack`](avfragmentedassettrack.md) — An object that provides the track-level interface to inspect a fragmented asset’s media tracks.
- [`AVFragmentMinding`](avfragmentminding.md) — A protocol that defines whether an asset supports fragment minding.
