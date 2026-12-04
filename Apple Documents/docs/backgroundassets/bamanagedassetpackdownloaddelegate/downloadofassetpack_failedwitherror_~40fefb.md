---
title: "downloadOfAssetPack:failedWithError:"
path: /documentation/backgroundassets/bamanagedassetpackdownloaddelegate/downloadofassetpack:failedwitherror:
url: https://developer.apple.com/documentation/backgroundassets/bamanagedassetpackdownloaddelegate/downloadofassetpack:failedwitherror:
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# downloadOfAssetPack:failedWithError:

*Instance Method*

Notifies the receiver that the download failed.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```occ
- (void) downloadOfAssetPack:(BAAssetPack *) assetPack failedWithError:(NSError *) error;
```

## Parameters

- `assetPack`: The asset pack.
- `error`: The error that occurred.

## See Also

### Tracking downloads

- [`downloadOfAssetPackBegan:`](downloadofassetpackbegan_~3a256e.md) — Notifies the receiver that the download began or resumed after being paused.
- [`downloadOfAssetPack:hasProgress:`](downloadofassetpack_hasprogress_~aacfbc.md) — Notifies the receiver that the download is in progress.
- [`downloadOfAssetPackPaused:`](downloadofassetpackpaused_~14077a.md) — Notifies the receiver that the download paused.
- [`downloadOfAssetPackFinished:`](downloadofassetpackfinished_~36cbcd.md) — Notifies the receiver that the download completed and that the asset pack is available locally.
