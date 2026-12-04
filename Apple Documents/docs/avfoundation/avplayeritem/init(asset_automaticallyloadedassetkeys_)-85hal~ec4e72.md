---
title: "init(asset:automaticallyLoadedAssetKeys:)"
path: /documentation/avfoundation/avplayeritem/init(asset:automaticallyloadedassetkeys:)-85hal
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/init(asset:automaticallyloadedassetkeys:)-85hal
kind: init
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(asset:automaticallyLoadedAssetKeys:)

*Initializer*

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
nonisolated convenience init(asset: any AVAsset & Sendable, automaticallyLoadedAssetKeys: [AVPartialAsyncProperty<AVAsset>])
```

## See Also

### Creating a player item

- [`init(url:)`](init(url_)-1xrtk~641840.md) — Creates a player item with a specified URL.
- [`init(asset:)`](init(asset_)-87rjl~e5c526.md) — Creates a player item for a specified asset.
- [`init(asset:)`](init(asset_)-1nme9~7f724b.md)
- [`init(asset:automaticallyLoadedAssetKeys:)`](init(asset_automaticallyloadedassetkeys_)-5czjh~fd0321.md) — Creates a player item for the asset, and automatically loads values for the specified properties.
- [`init(asset:automaticallyLoadedAssetKeys:)`](init(asset_automaticallyloadedassetkeys_)-8x4~59e21d.md) — Creates a player item with the specified asset and the asset keys to automatically load.
