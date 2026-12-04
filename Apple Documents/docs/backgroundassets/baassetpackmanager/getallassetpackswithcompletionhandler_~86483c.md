---
title: "getAllAssetPacksWithCompletionHandler:"
path: /documentation/backgroundassets/baassetpackmanager/getallassetpackswithcompletionhandler:
url: https://developer.apple.com/documentation/backgroundassets/baassetpackmanager/getallassetpackswithcompletionhandler:
kind: method
module: Background Assets
platforms: "iOS 26.0+ (deprecated 27.0), iPadOS 26.0+ (deprecated 27.0), Mac Catalyst 26.0+ (deprecated 27.0), macOS 26.0+ (deprecated 27.0), tvOS 26.0+ (deprecated 27.0), visionOS 26.0+ (deprecated 27.0)"
---

# getAllAssetPacksWithCompletionHandler:

*Instance Method*

Gets the asset packs that are available to download.

**Availability:** iOS 26.0+ (deprecated 27.0), iPadOS 26.0+ (deprecated 27.0), Mac Catalyst 26.0+ (deprecated 27.0), macOS 26.0+ (deprecated 27.0), tvOS 26.0+ (deprecated 27.0), visionOS 26.0+ (deprecated 27.0)

```occ
- (void) getAllAssetPacksWithCompletionHandler:(void (^)(NSSet<BAAssetPack *> *assetPacks, NSError *error)) completionHandler;
```

## Parameters

- `completionHandler`: A block that receives the asset packs or an error if one occurs.

## Discussion

This method may attempt to get the latest asset-pack information from the server.

## See Also

### Accessing asset packs

- [`getManifestWithCompletionHandler:`](getmanifestwithcompletionhandler_~c02b09.md) — Gets the manifest of asset packs that are available to download.
- [`BAAssetPackManifest`](../baassetpackmanifest.md) — A manifest of asset packs that are available to download.
- [`getAssetPackWithIdentifier:completionHandler:`](getassetpackwithidentifier_completionhandler_~d8d29a.md) — Gets the asset pack with the given identifier. *(deprecated)*
