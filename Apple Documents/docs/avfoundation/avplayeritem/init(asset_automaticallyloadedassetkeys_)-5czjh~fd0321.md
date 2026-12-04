---
title: "init(asset:automaticallyLoadedAssetKeys:)"
path: /documentation/avfoundation/avplayeritem/init(asset:automaticallyloadedassetkeys:)-5czjh
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/init(asset:automaticallyloadedassetkeys:)-5czjh
kind: init
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(asset:automaticallyLoadedAssetKeys:)

*Initializer*

Creates a player item for the asset, and automatically loads values for the specified properties.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@MainActor @preconcurrency convenience init(asset: AVAsset, automaticallyLoadedAssetKeys: [AVPartialAsyncProperty<AVAsset>] = [])
```

## Parameters

- `asset`: The asset to play.
- `automaticallyLoadedAssetKeys`: An array of property identifiers for which the system automatically loads a value.

## Discussion

The system automatically loads values for the specified property identifiers before the player item reaches an [`AVPlayerItem.Status.readyToPlay`](status-swift.enum/readytoplay.md) state. In this state, calling [`status(of:)`](../avasynchronouskeyvalueloading/status(of_)~0c5c7e.md) on a specified property identifier returns a value of [`AVAsyncProperty.Status.loaded(_:)`](../avasyncproperty/status/loaded(__)~bd704b.md) or [`AVAsyncProperty.Status.failed(_:)`](../avasyncproperty/status/failed(__)~b84328.md).

## See Also

### Creating a player item

- [`init(url:)`](init(url_)-1xrtk~641840.md) — Creates a player item with a specified URL.
- [`init(asset:)`](init(asset_)-87rjl~e5c526.md) — Creates a player item for a specified asset.
- [`init(asset:)`](init(asset_)-1nme9~7f724b.md)
- [`init(asset:automaticallyLoadedAssetKeys:)`](init(asset_automaticallyloadedassetkeys_)-85hal~ec4e72.md)
- [`init(asset:automaticallyLoadedAssetKeys:)`](init(asset_automaticallyloadedassetkeys_)-8x4~59e21d.md) — Creates a player item with the specified asset and the asset keys to automatically load.
