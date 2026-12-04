---
title: "delegate"
path: /documentation/backgroundassets/baassetpackmanager/delegate
url: https://developer.apple.com/documentation/backgroundassets/baassetpackmanager/delegate
kind: property
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# delegate

*Instance Property*

An object that receives notifications about events that occur as an asset pack is downloaded.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```occ
@property (weak, readwrite, nullable) id<BAManagedAssetPackDownloadDelegate> delegate;
```

## Mentioned in

- [Downloading Apple-hosted asset packs](../downloading-apple-hosted-asset-packs.md)

## See Also

### Tracking downloads

- [`BAManagedAssetPackDownloadDelegate`](../bamanagedassetpackdownloaddelegate.md) — An object that handles status updates when downloading an asset pack.
