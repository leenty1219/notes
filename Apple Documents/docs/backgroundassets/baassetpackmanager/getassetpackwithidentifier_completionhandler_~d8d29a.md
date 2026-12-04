---
title: "getAssetPackWithIdentifier:completionHandler:"
path: /documentation/backgroundassets/baassetpackmanager/getassetpackwithidentifier:completionhandler:
url: https://developer.apple.com/documentation/backgroundassets/baassetpackmanager/getassetpackwithidentifier:completionhandler:
kind: method
module: Background Assets
platforms: "iOS 26.0+ (deprecated 27.0), iPadOS 26.0+ (deprecated 27.0), Mac Catalyst 26.0+ (deprecated 27.0), macOS 26.0+ (deprecated 27.0), tvOS 26.0+ (deprecated 27.0), visionOS 26.0+ (deprecated 27.0)"
---

# getAssetPackWithIdentifier:completionHandler:

*Instance Method*

Gets the asset pack with the given identifier.

**Availability:** iOS 26.0+ (deprecated 27.0), iPadOS 26.0+ (deprecated 27.0), Mac Catalyst 26.0+ (deprecated 27.0), macOS 26.0+ (deprecated 27.0), tvOS 26.0+ (deprecated 27.0), visionOS 26.0+ (deprecated 27.0)

```occ
- (void) getAssetPackWithIdentifier:(NSString *) assetPackIdentifier completionHandler:(void (^)(BAAssetPack *assetPack, NSError *error)) completionHandler;
```

## Parameters

- `assetPackIdentifier`: The asset pack’s identifier.
- `completionHandler`: A block that receives the asset pack or an error if one occurs.

## Discussion

If no asset pack with the given identifier is found, then the block will receive an `NSError` object with [`BAManagedErrorCodeAssetPackNotFound`](../bamanagederrorcode/bamanagederrorcodeassetpacknotfound.md) as its code for the `error` parameter. This method may attempt to get the latest asset-pack information from the server. To force the system to get the latest information from the server unconditionally, send [`checkForUpdatesWithCompletionHandler:`](checkforupdateswithcompletionhandler_~669fd6.md) to the shared asset-pack manager.

## See Also

### Accessing asset packs

- [`getManifestWithCompletionHandler:`](getmanifestwithcompletionhandler_~c02b09.md) — Gets the manifest of asset packs that are available to download.
- [`BAAssetPackManifest`](../baassetpackmanifest.md) — A manifest of asset packs that are available to download.
- [`getAllAssetPacksWithCompletionHandler:`](getallassetpackswithcompletionhandler_~86483c.md) — Gets the asset packs that are available to download. *(deprecated)*
