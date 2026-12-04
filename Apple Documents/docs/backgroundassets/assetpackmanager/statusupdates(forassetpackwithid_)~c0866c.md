---
title: "statusUpdates(forAssetPackWithID:)"
path: /documentation/backgroundassets/assetpackmanager/statusupdates(forassetpackwithid:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/statusupdates(forassetpackwithid:)
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# statusUpdates(forAssetPackWithID:)

*Instance Method*

Returns an asynchronous sequence of download-status updates for the asset pack with the specified ID.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
nonisolated func statusUpdates(forAssetPackWithID assetPackID: String) -> some Sendable & AsyncSequence<AssetPackManager.DownloadStatusUpdate, Never>

```

## Parameters

- `assetPackID`: The asset pack’s ID.

## Return Value

An asynchronous sequence of download-status updates.

## Mentioned in

- [Downloading Apple-hosted asset packs](../downloading-apple-hosted-asset-packs.md)
- [Reducing download and storage demands with localized asset packs](../reducing-download-and-storage-demands-with-localized-asset-packs.md)

## Discussion

The sequence finishes after yielding [`AssetPackManager.DownloadStatusUpdate.finished(_:)`](downloadstatusupdate/finished(__)~27819d.md) or [`AssetPackManager.DownloadStatusUpdate.failed(_:_:)`](downloadstatusupdate/failed(____)~048bc7.md).

## See Also

### Tracking downloads

- [`statusUpdates`](statusupdates.md) — An asynchronous sequence of download-status updates for all asset packs.
- [`AssetPackManager.DownloadStatusUpdate`](downloadstatusupdate.md) — Statuses of an asset-pack download.
