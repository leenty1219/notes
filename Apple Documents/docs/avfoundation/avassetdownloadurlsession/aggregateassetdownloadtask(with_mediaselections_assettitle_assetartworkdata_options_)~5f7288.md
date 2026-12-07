---
title: "aggregateAssetDownloadTask(with:mediaSelections:assetTitle:assetArtworkData:options:)"
path: /documentation/avfoundation/avassetdownloadurlsession/aggregateassetdownloadtask(with:mediaselections:assettitle:assetartworkdata:options:)
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadurlsession/aggregateassetdownloadtask(with:mediaselections:assettitle:assetartworkdata:options:)
kind: method
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# aggregateAssetDownloadTask(with:mediaSelections:assetTitle:assetArtworkData:options:)

*Instance Method*

Creates a download task to download the asset and media selections.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func aggregateAssetDownloadTask(with URLAsset: AVURLAsset, mediaSelections: [AVMediaSelection], assetTitle title: String, assetArtworkData artworkData: Data?, options: [String : Any]? = nil) -> AVAggregateAssetDownloadTask?
```

## Parameters

- `URLAsset`: The asset to download to the local device.
- `mediaSelections`: An array of media selections to download.
- `title`: A human readable title for this asset in the user’s preferred language. The system displays this value in the usage pane of the Settings app.
- `artworkData`: Optional artwork data for this asset. The system displays the image in the usage pane of the Settings app.
- `options`: Configures custom behavior on the download task.

## Return Value

An aggregate asset download task.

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
- [`makeAssetDownloadTask(asset:assetTitle:assetArtworkData:options:)`](makeassetdownloadtask(asset_assettitle_assetartworkdata_options_)~184b57.md) — Creates a download task to download the asset. *(deprecated)*
- [`makeAssetDownloadTask(asset:destinationURL:options:)`](makeassetdownloadtask(asset_destinationurl_options_)~a44b94.md) — Creates a download task to download the asset to the indicated location. *(deprecated)*
