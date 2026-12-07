---
title: "playerItemWithAsset:"
path: /documentation/avfoundation/avplayeritem/playeritemwithasset:
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/playeritemwithasset:
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# playerItemWithAsset:

*Type Method*

Returns a new player item for a specified asset.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
+ (instancetype) playerItemWithAsset:(AVAsset *) asset;
```

## Parameters

- `asset`: The [`AVAsset`](../avasset.md) to be played.

## Return Value

A new player item, initialized to play `asset`.

## Discussion

This method is equivalent to invoking [`playerItemWithAsset:automaticallyLoadedAssetKeys:`](playeritemwithasset_automaticallyloadedassetkeys_~e3bc31.md), passing `["duration"]` as the value of `automaticallyLoadedAssetKeys`.

## See Also

### Creating a player item

- [`playerItemWithURL:`](playeritemwithurl_~124af1.md) — Returns a new player item with a specified URL.
- [`init(url:)`](init(url_)-1xrtk~641840.md) — Creates a player item with a specified URL.
- [`init(asset:)`](init(asset_)-87rjl~e5c526.md) — Creates a player item for a specified asset.
- [`playerItemWithAsset:automaticallyLoadedAssetKeys:`](playeritemwithasset_automaticallyloadedassetkeys_~e3bc31.md) — Creates a player item with the specified asset and the asset keys to automatically load.
- [`init(asset:automaticallyLoadedAssetKeys:)`](init(asset_automaticallyloadedassetkeys_)-8x4~59e21d.md) — Creates a player item with the specified asset and the asset keys to automatically load.
