---
title: "auxiliaryContentConfigurations"
path: /documentation/avfoundation/avassetdownloadconfiguration/auxiliarycontentconfigurations
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadconfiguration/auxiliarycontentconfigurations
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 10.0+"
---

# auxiliaryContentConfigurations

*Instance Property*

The configuration for the auxiliary content that the task downloads.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 10.0+

```swift
var auxiliaryContentConfigurations: [AVAssetDownloadContentConfiguration] { get set }
```

## See Also

### Accessing configuration details

- [`artworkData`](artworkdata.md) — A data value that represents the asset’s artwork.
- [`primaryContentConfiguration`](primarycontentconfiguration.md) — The configuration for the primary content that the task downloads.
- [`AVAssetDownloadContentConfiguration`](../avassetdownloadcontentconfiguration.md) — A configuration object that contains variant qualifiers and media options.
- [`optimizesAuxiliaryContentConfigurations`](optimizesauxiliarycontentconfigurations.md) — A Boolean value that indicates whether the task optimizes auxiliary content selection.
- [`downloadsInterstitialAssets`](downloadsinterstitialassets.md) — Download interstitial assets as listed in the index file. False by default.
- [`setInterstitialMediaSelectionCriteria(_:forMediaCharacteristic:)`](setinterstitialmediaselectioncriteria(__formediacharacteristic_)~962d2b.md) — Sets media selection on interstitials for this asset
