---
title: "makeAssetDownloadTask(asset:assetTitle:assetArtworkData:options:)"
path: /documentation/avfoundation/avassetdownloadurlsession/makeassetdownloadtask(asset:assettitle:assetartworkdata:options:)
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadurlsession/makeassetdownloadtask(asset:assettitle:assetartworkdata:options:)
kind: method
module: AVFoundation
platforms: "iOS 10.0+ (deprecated 27.0), iPadOS 10.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# makeAssetDownloadTask(asset:assetTitle:assetArtworkData:options:)

*Instance Method*

Creates a download task to download the asset.

**Availability:** iOS 10.0+ (deprecated 27.0), iPadOS 10.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func makeAssetDownloadTask(asset URLAsset: AVURLAsset, assetTitle title: String, assetArtworkData artworkData: Data?, options: [String : Any]? = nil) -> AVAssetDownloadTask?
```

## Parameters

- `URLAsset`: The HTTP Live Streaming asset to download.
- `title`: A human readable title for this asset in the user’s preferred language. The system displays this value in the usage pane of the Settings app.
- `artworkData`: Optional artwork data for this asset. The system displays the image in the usage pane of the Settings app.
- `options`: Configures custom behavior on the download task. You must provide an options dictionary to download nondefault media selections for HLS assets.

## Return Value

A new download task.

## Discussion

This method may return `nil` if you call it on an invalidated session.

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
- [`aggregateAssetDownloadTask(with:mediaSelections:assetTitle:assetArtworkData:options:)`](aggregateassetdownloadtask(with_mediaselections_assettitle_assetartworkdata_options_)~5f7288.md) — Creates a download task to download the asset and media selections. *(deprecated)*
- [`makeAssetDownloadTask(asset:destinationURL:options:)`](makeassetdownloadtask(asset_destinationurl_options_)~a44b94.md) — Creates a download task to download the asset to the indicated location. *(deprecated)*
