---
title: "AssetPackManager.DownloadStatusUpdate.began(_:)"
path: /documentation/backgroundassets/assetpackmanager/downloadstatusupdate/began(_:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/downloadstatusupdate/began(_:)
kind: case
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# AssetPackManager.DownloadStatusUpdate.began(_:)

*Case*

A status update that indicates that the download began or resumed after being paused.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
case began(AssetPack)
```

## See Also

### Tracking downloads

- [`AssetPackManager.DownloadStatusUpdate.downloading(_:_:)`](downloading(____)~1dc237.md) — A status update that indicates that the download is in progress.
- [`AssetPackManager.DownloadStatusUpdate.paused(_:)`](paused(__)~9cde25.md) — A status update that indicates that the download paused.
- [`AssetPackManager.DownloadStatusUpdate.finished(_:)`](finished(__)~27819d.md) — A status update that indicates that the download completed and that the asset pack is available locally.
- [`AssetPackManager.DownloadStatusUpdate.failed(_:_:)`](failed(____)~048bc7.md) — A status update that indicates that the download failed.
