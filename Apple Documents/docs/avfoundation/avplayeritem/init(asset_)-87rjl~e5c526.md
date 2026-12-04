---
title: "init(asset:)"
path: /documentation/avfoundation/avplayeritem/init(asset:)-87rjl
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/init(asset:)-87rjl
kind: init
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# init(asset:)

*Initializer*

Creates a player item for a specified asset.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
convenience init(asset: AVAsset)
```

## Parameters

- `asset`: The [`AVAsset`](../avasset.md) to be played.

## Return Value

A new player item, initialized to play `asset`.

## See Also

### Creating a player item

- [`init(url:)`](init(url_)-1xrtk~641840.md) — Creates a player item with a specified URL.
- [`init(asset:)`](init(asset_)-1nme9~7f724b.md)
- [`init(asset:automaticallyLoadedAssetKeys:)`](init(asset_automaticallyloadedassetkeys_)-5czjh~fd0321.md) — Creates a player item for the asset, and automatically loads values for the specified properties.
- [`init(asset:automaticallyLoadedAssetKeys:)`](init(asset_automaticallyloadedassetkeys_)-85hal~ec4e72.md)
- [`init(asset:automaticallyLoadedAssetKeys:)`](init(asset_automaticallyloadedassetkeys_)-8x4~59e21d.md) — Creates a player item with the specified asset and the asset keys to automatically load.
