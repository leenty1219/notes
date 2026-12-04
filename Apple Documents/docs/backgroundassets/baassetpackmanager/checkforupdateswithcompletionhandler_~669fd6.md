---
title: "checkForUpdatesWithCompletionHandler:"
path: /documentation/backgroundassets/baassetpackmanager/checkforupdateswithcompletionhandler:
url: https://developer.apple.com/documentation/backgroundassets/baassetpackmanager/checkforupdateswithcompletionhandler:
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# checkForUpdatesWithCompletionHandler:

*Instance Method*

Gets the latest asset-pack information from the server, updates outdated asset packs, and removes obsolete asset packs.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```occ
- (void) checkForUpdatesWithCompletionHandler:(void (^)(NSSet<NSString *> *updatingIdentifiers, NSSet<NSString *> *removedIdentifiers, NSError *error)) completionHandler;
```

## Parameters

- `completionHandler`: A block that receives a set of identifiers of asset packs that are being updated and a set of identifiers of removed asset packs or an error if one occurs.

## See Also

### Managing asset packs

- [`ensureLocalAvailabilityOfAssetPack:completionHandler:`](ensurelocalavailabilityofassetpack_completionhandler_~098cdf.md) — Ensures that the specified asset pack is available locally, performing a download if necessary.
- [`ensureLocalAvailabilityOfAssetPacks:completionHandler:`](ensurelocalavailabilityofassetpacks_completionhandler_~d2c27c.md) — Ensures that the specified asset packs are available locally.
- [`ensureLocalAvailabilityOfAssetPack:requireLatestVersion:completionHandler:`](ensurelocalavailabilityofassetpack_requirelatestversion_completionhandler_~3ed45a.md) — Ensures that the specified asset pack is available locally, performing a download if necessary.
- [`ensureLocalAvailabilityOfAssetPacks:requireLatestVersions:completionHandler:`](ensurelocalavailabilityofassetpacks_requirelatestversions_completionhandler_~2108d2.md) — Ensures that the specified asset packs are available locally, performing a batch download if necessary.
- [`assetPackIsAvailableLocallyWithIdentifier:`](assetpackisavailablelocallywithidentifier_~eec42d.md) — Checks whether the asset pack with the specified identifier is available locally.
- [`getStatusRelativeToAssetPack:completionHandler:`](getstatusrelativetoassetpack_completionhandler_~b031b8.md) — Gets the current status relative to a particular asset pack.
- [`getLocalStatusOfAssetPackWithIdentifier:completionHandler:`](getlocalstatusofassetpackwithidentifier_completionhandler_~ec394d.md) — Gets an asset pack’s local status.
- [`removeAssetPackWithIdentifier:completionHandler:`](removeassetpackwithidentifier_completionhandler_~194049.md) — Removes the specified asset pack from the device.
- [`getStatusOfAssetPackWithIdentifier:completionHandler:`](getstatusofassetpackwithidentifier_completionhandler_~f9a778.md) — Gets an asset pack’s status. *(deprecated)*
