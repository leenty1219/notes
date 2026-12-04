---
title: "AVAssetDownloadConfiguration"
path: /documentation/avfoundation/avassetdownloadconfiguration
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadconfiguration
kind: class
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 10.0+"
---

# AVAssetDownloadConfiguration

*Class*

An object that provides the configuration for a download task.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 10.0+

```swift
class AVAssetDownloadConfiguration
```

## Topics

### Creating a configuration

- [`init(asset:title:)`](avassetdownloadconfiguration/init(asset_title_)~7f7766.md) — Creates a download configuration for a media asset.

### Accessing configuration details

- [`artworkData`](avassetdownloadconfiguration/artworkdata.md) — A data value that represents the asset’s artwork.
- [`primaryContentConfiguration`](avassetdownloadconfiguration/primarycontentconfiguration.md) — The configuration for the primary content that the task downloads.
- [`auxiliaryContentConfigurations`](avassetdownloadconfiguration/auxiliarycontentconfigurations.md) — The configuration for the auxiliary content that the task downloads.
- [`AVAssetDownloadContentConfiguration`](avassetdownloadcontentconfiguration.md) — A configuration object that contains variant qualifiers and media options.
- [`optimizesAuxiliaryContentConfigurations`](avassetdownloadconfiguration/optimizesauxiliarycontentconfigurations.md) — A Boolean value that indicates whether the task optimizes auxiliary content selection.
- [`downloadsInterstitialAssets`](avassetdownloadconfiguration/downloadsinterstitialassets.md) — Download interstitial assets as listed in the index file. False by default.
- [`setInterstitialMediaSelectionCriteria(_:forMediaCharacteristic:)`](avassetdownloadconfiguration/setinterstitialmediaselectioncriteria(__formediacharacteristic_)~962d2b.md) — Sets media selection on interstitials for this asset

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Creating download tasks

- [`makeAssetDownloadTask(downloadConfiguration:)`](avassetdownloadurlsession/makeassetdownloadtask(downloadconfiguration_)~317a12.md) — Creates a download task that uses the specified configuration.
- [`makeAssetDownloadTask(asset:assetTitle:assetArtworkData:options:)`](avassetdownloadurlsession/makeassetdownloadtask(asset_assettitle_assetartworkdata_options_)~184b57.md) — Creates a download task to download the asset. *(deprecated)*
- [`aggregateAssetDownloadTask(with:mediaSelections:assetTitle:assetArtworkData:options:)`](avassetdownloadurlsession/aggregateassetdownloadtask(with_mediaselections_assettitle_assetartworkdata_options_)~5f7288.md) — Creates a download task to download the asset and media selections. *(deprecated)*
- [`makeAssetDownloadTask(asset:destinationURL:options:)`](avassetdownloadurlsession/makeassetdownloadtask(asset_destinationurl_options_)~a44b94.md) — Creates a download task to download the asset to the indicated location. *(deprecated)*
