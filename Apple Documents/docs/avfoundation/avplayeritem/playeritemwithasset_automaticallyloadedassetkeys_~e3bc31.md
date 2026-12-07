---
title: "playerItemWithAsset:automaticallyLoadedAssetKeys:"
path: /documentation/avfoundation/avplayeritem/playeritemwithasset:automaticallyloadedassetkeys:
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/playeritemwithasset:automaticallyloadedassetkeys:
kind: method
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# playerItemWithAsset:automaticallyLoadedAssetKeys:

*Type Method*

Creates a player item with the specified asset and the asset keys to automatically load.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
+ (instancetype) playerItemWithAsset:(AVAsset *) asset automaticallyLoadedAssetKeys:(NSArray<NSString *> *) automaticallyLoadedAssetKeys;
```

## Parameters

- `asset`: An instance of [`AVAsset`](../avasset.md).
- `automaticallyLoadedAssetKeys`: An array of strings, each representing a property key defined by [`AVAsset`](../avasset.md).

## Return Value

An initialized instance of `AVPlayerItem`.

## Discussion

The value of each key in `automaticallyLoadedAssetKeys` will automatically be loaded by the underlying [`AVAsset`](../avasset.md) before the player item achieves the status [`AVPlayerItem.Status.readyToPlay`](status-swift.enum/readytoplay.md); i.e. when the item is ready to play, the value returned by invoking the [`asset`](asset.md) property’s [`statusOfValue(forKey:error:)`](../avasynchronouskeyvalueloading/statusofvalue(forkey_error_)~c14302.md) method will be one of the terminal status values, either [`AVKeyValueStatus.loaded`](../avkeyvaluestatus/loaded.md), [`AVKeyValueStatus.failed`](../avkeyvaluestatus/failed.md), or [`AVKeyValueStatus.cancelled`](../avkeyvaluestatus/cancelled.md).

## See Also

### Creating a player item

- [`playerItemWithURL:`](playeritemwithurl_~124af1.md) — Returns a new player item with a specified URL.
- [`init(url:)`](init(url_)-1xrtk~641840.md) — Creates a player item with a specified URL.
- [`playerItemWithAsset:`](playeritemwithasset_~6fb46c.md) — Returns a new player item for a specified asset.
- [`init(asset:)`](init(asset_)-87rjl~e5c526.md) — Creates a player item for a specified asset.
- [`init(asset:automaticallyLoadedAssetKeys:)`](init(asset_automaticallyloadedassetkeys_)-8x4~59e21d.md) — Creates a player item with the specified asset and the asset keys to automatically load.
