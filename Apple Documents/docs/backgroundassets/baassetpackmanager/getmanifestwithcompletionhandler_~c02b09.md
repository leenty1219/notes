---
title: "getManifestWithCompletionHandler:"
path: /documentation/backgroundassets/baassetpackmanager/getmanifestwithcompletionhandler:
url: https://developer.apple.com/documentation/backgroundassets/baassetpackmanager/getmanifestwithcompletionhandler:
kind: method
module: Background Assets
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# getManifestWithCompletionHandler:

*Instance Method*

Gets the manifest of asset packs that are available to download.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```occ
- (void) getManifestWithCompletionHandler:(void (^)(BAAssetPackManifest *manifest, NSError *error)) completionHandler;
```

## Parameters

- `completionHandler`: A block that receives the manifest or an error if one occurs.

## Mentioned in

- [Reducing download and storage demands with localized asset packs](../reducing-download-and-storage-demands-with-localized-asset-packs.md)

## See Also

### Accessing asset packs

- [`BAAssetPackManifest`](../baassetpackmanifest.md) — A manifest of asset packs that are available to download.
- [`getAllAssetPacksWithCompletionHandler:`](getallassetpackswithcompletionhandler_~86483c.md) — Gets the asset packs that are available to download. *(deprecated)*
- [`getAssetPackWithIdentifier:completionHandler:`](getassetpackwithidentifier_completionhandler_~d8d29a.md) — Gets the asset pack with the given identifier. *(deprecated)*
