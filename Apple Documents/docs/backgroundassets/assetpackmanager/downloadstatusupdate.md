---
title: "AssetPackManager.DownloadStatusUpdate"
path: /documentation/backgroundassets/assetpackmanager/downloadstatusupdate
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/downloadstatusupdate
kind: enum
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# AssetPackManager.DownloadStatusUpdate

*Enumeration*

Statuses of an asset-pack download.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
enum DownloadStatusUpdate
```

## Overview

An asset pack is available locally only after a [`AssetPackManager.DownloadStatusUpdate.finished(_:)`](downloadstatusupdate/finished(__)~27819d.md) status update is posted.

## Topics

### Tracking downloads

- [`AssetPackManager.DownloadStatusUpdate.began(_:)`](downloadstatusupdate/began(__)~bc5f25.md) — A status update that indicates that the download began or resumed after being paused.
- [`AssetPackManager.DownloadStatusUpdate.downloading(_:_:)`](downloadstatusupdate/downloading(____)~1dc237.md) — A status update that indicates that the download is in progress.
- [`AssetPackManager.DownloadStatusUpdate.paused(_:)`](downloadstatusupdate/paused(__)~9cde25.md) — A status update that indicates that the download paused.
- [`AssetPackManager.DownloadStatusUpdate.finished(_:)`](downloadstatusupdate/finished(__)~27819d.md) — A status update that indicates that the download completed and that the asset pack is available locally.
- [`AssetPackManager.DownloadStatusUpdate.failed(_:_:)`](downloadstatusupdate/failed(____)~048bc7.md) — A status update that indicates that the download failed.

## Relationships

### Conforms To

- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Tracking downloads

- [`statusUpdates`](statusupdates.md) — An asynchronous sequence of download-status updates for all asset packs.
- [`statusUpdates(forAssetPackWithID:)`](statusupdates(forassetpackwithid_)~c0866c.md) — Returns an asynchronous sequence of download-status updates for the asset pack with the specified ID.
