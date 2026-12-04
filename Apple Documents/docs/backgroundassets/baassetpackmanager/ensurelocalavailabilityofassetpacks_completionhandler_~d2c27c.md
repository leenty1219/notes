---
title: "ensureLocalAvailabilityOfAssetPacks:completionHandler:"
path: /documentation/backgroundassets/baassetpackmanager/ensurelocalavailabilityofassetpacks:completionhandler:
url: https://developer.apple.com/documentation/backgroundassets/baassetpackmanager/ensurelocalavailabilityofassetpacks:completionhandler:
kind: method
module: Background Assets
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# ensureLocalAvailabilityOfAssetPacks:completionHandler:

*Instance Method*

Ensures that the specified asset packs are available locally.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```occ
- (void) ensureLocalAvailabilityOfAssetPacks:(NSSet<BAAssetPack *> *) assetPacks completionHandler:(void (^)(NSError *error)) completionHandler;
```

## Parameters

- `assetPacks`: The asset packs the local availability of which to ensure.
- `completionHandler`: A block that’s called when the asset packs are all available locally or that receives an error if one occurs.

## Discussion

This method checks whether the asset packs are currently downloaded. If any aren’t, then the system schedules them to be downloaded and calls the completion handler with `nil` for the completion handler’s `error` parameter when all of the downloads finish. The framework guarantees that the requested asset packs are available locally after this method calls the completion handler with `nil` for the `error` parameter. If this method calls the completion handler with a non-`nil` value for `error`, then the asset packs *aren’t* all guaranteed to be available locally. You can optionally monitor download progress by attaching a delegate object to [`delegate`](delegate.md).

> **Note**
>
> This method doesn’t check for updates. It’s equivalent to calling [`ensureLocalAvailabilityOfAssetPacks:requireLatestVersions:completionHandler:`](ensurelocalavailabilityofassetpacks_requirelatestversions_completionhandler_~2108d2.md) and passing `NO` to the `shouldUpdate` parameter.

## See Also

### Managing asset packs

- [`checkForUpdatesWithCompletionHandler:`](checkforupdateswithcompletionhandler_~669fd6.md) — Gets the latest asset-pack information from the server, updates outdated asset packs, and removes obsolete asset packs.
- [`ensureLocalAvailabilityOfAssetPack:completionHandler:`](ensurelocalavailabilityofassetpack_completionhandler_~098cdf.md) — Ensures that the specified asset pack is available locally, performing a download if necessary.
- [`ensureLocalAvailabilityOfAssetPack:requireLatestVersion:completionHandler:`](ensurelocalavailabilityofassetpack_requirelatestversion_completionhandler_~3ed45a.md) — Ensures that the specified asset pack is available locally, performing a download if necessary.
- [`ensureLocalAvailabilityOfAssetPacks:requireLatestVersions:completionHandler:`](ensurelocalavailabilityofassetpacks_requirelatestversions_completionhandler_~2108d2.md) — Ensures that the specified asset packs are available locally, performing a batch download if necessary.
- [`assetPackIsAvailableLocallyWithIdentifier:`](assetpackisavailablelocallywithidentifier_~eec42d.md) — Checks whether the asset pack with the specified identifier is available locally.
- [`getStatusRelativeToAssetPack:completionHandler:`](getstatusrelativetoassetpack_completionhandler_~b031b8.md) — Gets the current status relative to a particular asset pack.
- [`getLocalStatusOfAssetPackWithIdentifier:completionHandler:`](getlocalstatusofassetpackwithidentifier_completionhandler_~ec394d.md) — Gets an asset pack’s local status.
- [`removeAssetPackWithIdentifier:completionHandler:`](removeassetpackwithidentifier_completionhandler_~194049.md) — Removes the specified asset pack from the device.
- [`getStatusOfAssetPackWithIdentifier:completionHandler:`](getstatusofassetpackwithidentifier_completionhandler_~f9a778.md) — Gets an asset pack’s status. *(deprecated)*
