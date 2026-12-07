---
title: "makeAssetDownloadTask(downloadConfiguration:)"
path: /documentation/avfoundation/avassetdownloadurlsession/makeassetdownloadtask(downloadconfiguration:)
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadurlsession/makeassetdownloadtask(downloadconfiguration:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 8.0+"
---

# makeAssetDownloadTask(downloadConfiguration:)

*Instance Method*

Creates a download task that uses the specified configuration.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 8.0+

```swift
func makeAssetDownloadTask(downloadConfiguration: AVAssetDownloadConfiguration) -> AVAssetDownloadTask
```

## Parameters

- `downloadConfiguration`: The configuration that the task uses.

## Return Value

A new download task.

## Discussion

This method raises an exception if you call it on an invalidated session.

## See Also

### Creating download tasks

- [`AVAssetDownloadConfiguration`](../avassetdownloadconfiguration.md) — An object that provides the configuration for a download task.
- [`makeAssetDownloadTask(asset:assetTitle:assetArtworkData:options:)`](makeassetdownloadtask(asset_assettitle_assetartworkdata_options_)~184b57.md) — Creates a download task to download the asset. *(deprecated)*
- [`aggregateAssetDownloadTask(with:mediaSelections:assetTitle:assetArtworkData:options:)`](aggregateassetdownloadtask(with_mediaselections_assettitle_assetartworkdata_options_)~5f7288.md) — Creates a download task to download the asset and media selections. *(deprecated)*
- [`makeAssetDownloadTask(asset:destinationURL:options:)`](makeassetdownloadtask(asset_destinationurl_options_)~a44b94.md) — Creates a download task to download the asset to the indicated location. *(deprecated)*
