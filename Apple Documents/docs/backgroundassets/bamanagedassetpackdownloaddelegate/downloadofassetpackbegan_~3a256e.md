---
title: "downloadOfAssetPackBegan:"
path: /documentation/backgroundassets/bamanagedassetpackdownloaddelegate/downloadofassetpackbegan:
url: https://developer.apple.com/documentation/backgroundassets/bamanagedassetpackdownloaddelegate/downloadofassetpackbegan:
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# downloadOfAssetPackBegan:

*Instance Method*

Notifies the receiver that the download began or resumed after being paused.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```occ
- (void) downloadOfAssetPackBegan:(BAAssetPack *) assetPack;
```

## Parameters

- `assetPack`: The asset pack.

## See Also

### Tracking downloads

- [`downloadOfAssetPack:hasProgress:`](downloadofassetpack_hasprogress_~aacfbc.md) — Notifies the receiver that the download is in progress.
- [`downloadOfAssetPackPaused:`](downloadofassetpackpaused_~14077a.md) — Notifies the receiver that the download paused.
- [`downloadOfAssetPackFinished:`](downloadofassetpackfinished_~36cbcd.md) — Notifies the receiver that the download completed and that the asset pack is available locally.
- [`downloadOfAssetPack:failedWithError:`](downloadofassetpack_failedwitherror_~40fefb.md) — Notifies the receiver that the download failed.
