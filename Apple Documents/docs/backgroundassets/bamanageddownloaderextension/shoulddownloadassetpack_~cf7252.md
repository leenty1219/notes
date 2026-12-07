---
title: "shouldDownloadAssetPack:"
path: /documentation/backgroundassets/bamanageddownloaderextension/shoulddownloadassetpack:
url: https://developer.apple.com/documentation/backgroundassets/bamanageddownloaderextension/shoulddownloadassetpack:
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# shouldDownloadAssetPack:

*Instance Method*

Determines whether to download an asset pack.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```occ
- (BOOL) shouldDownloadAssetPack:(BAAssetPack *) assetPack;
```

## Parameters

- `assetPack`: An asset pack that’s being considered as a candidate to be downloaded.

## Return Value

Whether the asset pack should be downloaded.

## Discussion

By default, the system automatically downloads all applicable asset packs with either “essential” or “prefetch” download policies for the current installation event type. You can optionally implement this method to filter out unwanted asset packs at runtime.
