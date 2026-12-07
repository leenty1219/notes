---
title: "AssetPackManager.DownloadStatusUpdate.failed(_:_:)"
path: /documentation/backgroundassets/assetpackmanager/downloadstatusupdate/failed(_:_:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/downloadstatusupdate/failed(_:_:)
kind: case
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# AssetPackManager.DownloadStatusUpdate.failed(_:_:)

*Case*

A status update that indicates that the download failed.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
case failed(AssetPack, any Error)
```

## See Also

### Tracking downloads

- [`AssetPackManager.DownloadStatusUpdate.began(_:)`](began(__)~bc5f25.md) — A status update that indicates that the download began or resumed after being paused.
- [`AssetPackManager.DownloadStatusUpdate.downloading(_:_:)`](downloading(____)~1dc237.md) — A status update that indicates that the download is in progress.
- [`AssetPackManager.DownloadStatusUpdate.paused(_:)`](paused(__)~9cde25.md) — A status update that indicates that the download paused.
- [`AssetPackManager.DownloadStatusUpdate.finished(_:)`](finished(__)~27819d.md) — A status update that indicates that the download completed and that the asset pack is available locally.
