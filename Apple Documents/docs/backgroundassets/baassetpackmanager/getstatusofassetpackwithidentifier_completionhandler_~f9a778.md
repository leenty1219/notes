---
title: "getStatusOfAssetPackWithIdentifier:completionHandler:"
path: /documentation/backgroundassets/baassetpackmanager/getstatusofassetpackwithidentifier:completionhandler:
url: https://developer.apple.com/documentation/backgroundassets/baassetpackmanager/getstatusofassetpackwithidentifier:completionhandler:
kind: method
module: Background Assets
platforms: "iOS 26.0+ (deprecated 26.4), iPadOS 26.0+ (deprecated 26.4), Mac Catalyst 26.0+ (deprecated 26.4), macOS 26.0+ (deprecated 26.4), tvOS 26.0+ (deprecated 26.4), visionOS 26.0+ (deprecated 26.4)"
---

# getStatusOfAssetPackWithIdentifier:completionHandler:

*Instance Method*

Gets an asset pack’s status.

**Availability:** iOS 26.0+ (deprecated 26.4), iPadOS 26.0+ (deprecated 26.4), Mac Catalyst 26.0+ (deprecated 26.4), macOS 26.0+ (deprecated 26.4), tvOS 26.0+ (deprecated 26.4), visionOS 26.0+ (deprecated 26.4)

```occ
- (void) getStatusOfAssetPackWithIdentifier:(NSString *) assetPackIdentifier completionHandler:(void (^)(BAAssetPackStatus status, NSError *error)) completionHandler;
```

## Parameters

- `assetPackIdentifier`: The asset pack’s identifier.
- `completionHandler`: A block that receives the asset pack’s status or an error if one occurs.

## Discussion

If no asset pack with the specified identifier is found, then the block will receive an `NSError` object with [`BAManagedErrorCodeAssetPackNotFound`](../bamanagederrorcode/bamanagederrorcodeassetpacknotfound.md) as its code for the `error` parameter. This method attempts to get the latest asset-pack information from the server. It doesn’t automatically trigger any downloads, updates, or removals.

## See Also

### Managing asset packs

- [`checkForUpdatesWithCompletionHandler:`](checkforupdateswithcompletionhandler_~669fd6.md) — Gets the latest asset-pack information from the server, updates outdated asset packs, and removes obsolete asset packs.
- [`ensureLocalAvailabilityOfAssetPack:completionHandler:`](ensurelocalavailabilityofassetpack_completionhandler_~098cdf.md) — Ensures that the specified asset pack is available locally, performing a download if necessary.
- [`ensureLocalAvailabilityOfAssetPacks:completionHandler:`](ensurelocalavailabilityofassetpacks_completionhandler_~d2c27c.md) — Ensures that the specified asset packs are available locally.
- [`ensureLocalAvailabilityOfAssetPack:requireLatestVersion:completionHandler:`](ensurelocalavailabilityofassetpack_requirelatestversion_completionhandler_~3ed45a.md) — Ensures that the specified asset pack is available locally, performing a download if necessary.
- [`ensureLocalAvailabilityOfAssetPacks:requireLatestVersions:completionHandler:`](ensurelocalavailabilityofassetpacks_requirelatestversions_completionhandler_~2108d2.md) — Ensures that the specified asset packs are available locally, performing a batch download if necessary.
- [`assetPackIsAvailableLocallyWithIdentifier:`](assetpackisavailablelocallywithidentifier_~eec42d.md) — Checks whether the asset pack with the specified identifier is available locally.
- [`getStatusRelativeToAssetPack:completionHandler:`](getstatusrelativetoassetpack_completionhandler_~b031b8.md) — Gets the current status relative to a particular asset pack.
- [`getLocalStatusOfAssetPackWithIdentifier:completionHandler:`](getlocalstatusofassetpackwithidentifier_completionhandler_~ec394d.md) — Gets an asset pack’s local status.
- [`removeAssetPackWithIdentifier:completionHandler:`](removeassetpackwithidentifier_completionhandler_~194049.md) — Removes the specified asset pack from the device.
