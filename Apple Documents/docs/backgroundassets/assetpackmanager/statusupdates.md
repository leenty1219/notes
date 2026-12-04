---
title: "statusUpdates"
path: /documentation/backgroundassets/assetpackmanager/statusupdates
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/statusupdates
kind: property
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# statusUpdates

*Instance Property*

An asynchronous sequence of download-status updates for all asset packs.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
final let statusUpdates: some Sendable & AsyncSequence<AssetPackManager.DownloadStatusUpdate, Never>
```

## Discussion

The sequence never finishes.

## See Also

### Tracking downloads

- [`statusUpdates(forAssetPackWithID:)`](statusupdates(forassetpackwithid_)~c0866c.md) — Returns an asynchronous sequence of download-status updates for the asset pack with the specified ID.
- [`AssetPackManager.DownloadStatusUpdate`](downloadstatusupdate.md) — Statuses of an asset-pack download.
