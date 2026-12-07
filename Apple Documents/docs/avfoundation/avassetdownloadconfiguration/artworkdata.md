---
title: "artworkData"
path: /documentation/avfoundation/avassetdownloadconfiguration/artworkdata
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadconfiguration/artworkdata
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 10.0+"
---

# artworkData

*Instance Property*

A data value that represents the asset’s artwork.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 10.0+

```swift
var artworkData: Data? { get set }
```

## Discussion

The system displays this image in the usage pane of the Settings app.

## See Also

### Accessing configuration details

- [`primaryContentConfiguration`](primarycontentconfiguration.md) — The configuration for the primary content that the task downloads.
- [`auxiliaryContentConfigurations`](auxiliarycontentconfigurations.md) — The configuration for the auxiliary content that the task downloads.
- [`AVAssetDownloadContentConfiguration`](../avassetdownloadcontentconfiguration.md) — A configuration object that contains variant qualifiers and media options.
- [`optimizesAuxiliaryContentConfigurations`](optimizesauxiliarycontentconfigurations.md) — A Boolean value that indicates whether the task optimizes auxiliary content selection.
- [`downloadsInterstitialAssets`](downloadsinterstitialassets.md) — Download interstitial assets as listed in the index file. False by default.
- [`setInterstitialMediaSelectionCriteria(_:forMediaCharacteristic:)`](setinterstitialmediaselectioncriteria(__formediacharacteristic_)~962d2b.md) — Sets media selection on interstitials for this asset
