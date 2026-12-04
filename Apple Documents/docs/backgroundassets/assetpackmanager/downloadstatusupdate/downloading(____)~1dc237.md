---
title: "AssetPackManager.DownloadStatusUpdate.downloading(_:_:)"
path: /documentation/backgroundassets/assetpackmanager/downloadstatusupdate/downloading(_:_:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/downloadstatusupdate/downloading(_:_:)
kind: case
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# AssetPackManager.DownloadStatusUpdate.downloading(_:_:)

*Case*

A status update that indicates that the download is in progress.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
case downloading(AssetPack, Progress)
```

## See Also

### Tracking downloads

- [`AssetPackManager.DownloadStatusUpdate.began(_:)`](began(__)~bc5f25.md) — A status update that indicates that the download began or resumed after being paused.
- [`AssetPackManager.DownloadStatusUpdate.paused(_:)`](paused(__)~9cde25.md) — A status update that indicates that the download paused.
- [`AssetPackManager.DownloadStatusUpdate.finished(_:)`](finished(__)~27819d.md) — A status update that indicates that the download completed and that the asset pack is available locally.
- [`AssetPackManager.DownloadStatusUpdate.failed(_:_:)`](failed(____)~048bc7.md) — A status update that indicates that the download failed.
