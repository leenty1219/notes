---
title: "playerItemWithURL:"
path: /documentation/avfoundation/avplayeritem/playeritemwithurl:
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/playeritemwithurl:
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# playerItemWithURL:

*Type Method*

Returns a new player item with a specified URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
+ (instancetype) playerItemWithURL:(NSURL *) URL;
```

## Parameters

- `URL`: A URL identifying the media resource to be played.

## Return Value

A new player item, prepared to use `URL`.

## Discussion

This method immediately returns the item, but with the status [`AVPlayerItem.Status.unknown`](status-swift.enum/unknown.md).

Associating the player item with an [`AVPlayer`](../avplayer.md) immediately begins enqueuing its media and preparing it for playback. If the URL contains valid data that can be used by the player item, its status later changes to [`AVPlayerItem.Status.readyToPlay`](status-swift.enum/readytoplay.md). If the URL contains no valid data or otherwise can’t be used by the player item, its status later changes to [`AVPlayerItem.Status.failed`](status-swift.enum/failed.md). You can determine the nature of the failure by querying the player item’s [`error`](error.md) property.

## See Also

### Creating a player item

- [`init(url:)`](init(url_)-1xrtk~641840.md) — Creates a player item with a specified URL.
- [`playerItemWithAsset:`](playeritemwithasset_~6fb46c.md) — Returns a new player item for a specified asset.
- [`init(asset:)`](init(asset_)-87rjl~e5c526.md) — Creates a player item for a specified asset.
- [`playerItemWithAsset:automaticallyLoadedAssetKeys:`](playeritemwithasset_automaticallyloadedassetkeys_~e3bc31.md) — Creates a player item with the specified asset and the asset keys to automatically load.
- [`init(asset:automaticallyLoadedAssetKeys:)`](init(asset_automaticallyloadedassetkeys_)-8x4~59e21d.md) — Creates a player item with the specified asset and the asset keys to automatically load.
