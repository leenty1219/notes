---
title: "makeAssetDownloadTask(asset:destinationURL:options:)"
path: /documentation/avfoundation/avassetdownloadurlsession/makeassetdownloadtask(asset:destinationurl:options:)
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadurlsession/makeassetdownloadtask(asset:destinationurl:options:)
kind: method
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 10.0), iPadOS 9.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# makeAssetDownloadTask(asset:destinationURL:options:)

*Instance Method*

Creates a download task to download the asset to the indicated location.

**Availability:** iOS 9.0+ (deprecated 10.0), iPadOS 9.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
func makeAssetDownloadTask(asset URLAsset: AVURLAsset, destinationURL: URL, options: [String : Any]? = nil) -> AVAssetDownloadTask?
```

## Parameters

- `URLAsset`: The asset to download to the local device.
- `destinationURL`: The local file URL to download the asset to.
- `options`: Configures non-default behavior for the download task. To download nondefault media selections, you must indicate download options.

## Return Value

A new download task.

## Topics

### Download option keys

- [`AVAssetDownloadTaskMinimumRequiredMediaBitrateKey`](../avassetdownloadtaskminimumrequiredmediabitratekey.md) — A key that indicates the minimum bit rate of the variant to download. *(deprecated)*
- [`AVAssetDownloadTaskMinimumRequiredPresentationSizeKey`](../avassetdownloadtaskminimumrequiredpresentationsizekey.md) — A key that indicates the minimum presentation size of the variant to download. *(deprecated)*
- [`AVAssetDownloadTaskMediaSelectionKey`](../avassetdownloadtaskmediaselectionkey.md) — A key that indicates which media selection to download. *(deprecated)*
- [`AVAssetDownloadTaskMediaSelectionPrefersMultichannelKey`](../avassetdownloadtaskmediaselectionprefersmultichannelkey.md) — A key that indicates whether the task downloads media selections with support for multichannel playback, when available. *(deprecated)*
- [`AVAssetDownloadTaskPrefersHDRKey`](../avassetdownloadtaskprefershdrkey.md) — A key that indicates whether the task downloads HDR instead of SDR video, when available. *(deprecated)*
- [`AVAssetDownloadTaskPrefersLosslessAudioKey`](../avassetdownloadtaskpreferslosslessaudiokey.md) — A key that indicates whether the task downloads media selections in lossless audio format, when available. *(deprecated)*

## See Also

### Creating download tasks

- [`makeAssetDownloadTask(downloadConfiguration:)`](makeassetdownloadtask(downloadconfiguration_)~317a12.md) — Creates a download task that uses the specified configuration.
- [`AVAssetDownloadConfiguration`](../avassetdownloadconfiguration.md) — An object that provides the configuration for a download task.
- [`makeAssetDownloadTask(asset:assetTitle:assetArtworkData:options:)`](makeassetdownloadtask(asset_assettitle_assetartworkdata_options_)~184b57.md) — Creates a download task to download the asset. *(deprecated)*
- [`aggregateAssetDownloadTask(with:mediaSelections:assetTitle:assetArtworkData:options:)`](aggregateassetdownloadtask(with_mediaselections_assettitle_assetartworkdata_options_)~5f7288.md) — Creates a download task to download the asset and media selections. *(deprecated)*
