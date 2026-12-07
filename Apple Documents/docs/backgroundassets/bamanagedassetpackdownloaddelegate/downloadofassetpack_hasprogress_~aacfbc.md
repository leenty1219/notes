---
title: "downloadOfAssetPack:hasProgress:"
path: /documentation/backgroundassets/bamanagedassetpackdownloaddelegate/downloadofassetpack:hasprogress:
url: https://developer.apple.com/documentation/backgroundassets/bamanagedassetpackdownloaddelegate/downloadofassetpack:hasprogress:
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# downloadOfAssetPack:hasProgress:

*Instance Method*

Notifies the receiver that the download is in progress.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```occ
- (void) downloadOfAssetPack:(BAAssetPack *) assetPack hasProgress:(NSProgress *) progress;
```

## Parameters

- `assetPack`: The asset pack.
- `progress`: The download progress.

## See Also

### Tracking downloads

- [`downloadOfAssetPackBegan:`](downloadofassetpackbegan_~3a256e.md) — Notifies the receiver that the download began or resumed after being paused.
- [`downloadOfAssetPackPaused:`](downloadofassetpackpaused_~14077a.md) — Notifies the receiver that the download paused.
- [`downloadOfAssetPackFinished:`](downloadofassetpackfinished_~36cbcd.md) — Notifies the receiver that the download completed and that the asset pack is available locally.
- [`downloadOfAssetPack:failedWithError:`](downloadofassetpack_failedwitherror_~40fefb.md) — Notifies the receiver that the download failed.
