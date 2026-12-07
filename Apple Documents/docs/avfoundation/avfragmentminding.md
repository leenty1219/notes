---
title: "AVFragmentMinding"
path: /documentation/avfoundation/avfragmentminding
url: https://developer.apple.com/documentation/avfoundation/avfragmentminding
kind: protocol
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVFragmentMinding

*Protocol*

A protocol that defines whether an asset supports fragment minding.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol AVFragmentMinding
```

## Topics

### Fragment minder association

- [`isAssociatedWithFragmentMinder`](avfragmentminding/isassociatedwithfragmentminder.md) — A Boolean value that indicates whether an asset that supports fragment minding is currently associated with a fragment minder.

## Relationships

### Conforming Types

- [`AVFragmentedAsset`](avfragmentedasset.md) — An asset with a duration that the system can extend without modifying its existing media data.
- [`AVFragmentedMovie`](avfragmentedmovie.md) — An object that represents a fragmented movie file.

## See Also

### Fragmented assets

- [`AVFragmentedAsset`](avfragmentedasset.md) — An asset with a duration that the system can extend without modifying its existing media data.
- [`AVFragmentedAssetTrack`](avfragmentedassettrack.md) — An object that provides the track-level interface to inspect a fragmented asset’s media tracks.
- [`AVFragmentedAssetMinder`](avfragmentedassetminder.md) — An object that periodically checks whether the system adds new fragments to a fragmented asset.
