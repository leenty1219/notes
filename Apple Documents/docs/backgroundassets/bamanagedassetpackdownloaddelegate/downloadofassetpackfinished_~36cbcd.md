---
title: "downloadOfAssetPackFinished:"
path: /documentation/backgroundassets/bamanagedassetpackdownloaddelegate/downloadofassetpackfinished:
url: https://developer.apple.com/documentation/backgroundassets/bamanagedassetpackdownloaddelegate/downloadofassetpackfinished:
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# downloadOfAssetPackFinished:

*Instance Method*

Notifies the receiver that the download completed and that the asset pack is available locally.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```occ
- (void) downloadOfAssetPackFinished:(BAAssetPack *) assetPack;
```

## Parameters

- `assetPack`: The asset pack.

## See Also

### Tracking downloads

- [`downloadOfAssetPackBegan:`](downloadofassetpackbegan_~3a256e.md) — Notifies the receiver that the download began or resumed after being paused.
- [`downloadOfAssetPack:hasProgress:`](downloadofassetpack_hasprogress_~aacfbc.md) — Notifies the receiver that the download is in progress.
- [`downloadOfAssetPackPaused:`](downloadofassetpackpaused_~14077a.md) — Notifies the receiver that the download paused.
- [`downloadOfAssetPack:failedWithError:`](downloadofassetpack_failedwitherror_~40fefb.md) — Notifies the receiver that the download failed.
