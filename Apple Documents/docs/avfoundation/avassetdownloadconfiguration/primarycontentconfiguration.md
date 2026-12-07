---
title: "primaryContentConfiguration"
path: /documentation/avfoundation/avassetdownloadconfiguration/primarycontentconfiguration
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadconfiguration/primarycontentconfiguration
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 10.0+"
---

# primaryContentConfiguration

*Instance Property*

The configuration for the primary content that the task downloads.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 10.0+

```swift
var primaryContentConfiguration: AVAssetDownloadContentConfiguration { get }
```

## See Also

### Accessing configuration details

- [`artworkData`](artworkdata.md) — A data value that represents the asset’s artwork.
- [`auxiliaryContentConfigurations`](auxiliarycontentconfigurations.md) — The configuration for the auxiliary content that the task downloads.
- [`AVAssetDownloadContentConfiguration`](../avassetdownloadcontentconfiguration.md) — A configuration object that contains variant qualifiers and media options.
- [`optimizesAuxiliaryContentConfigurations`](optimizesauxiliarycontentconfigurations.md) — A Boolean value that indicates whether the task optimizes auxiliary content selection.
- [`downloadsInterstitialAssets`](downloadsinterstitialassets.md) — Download interstitial assets as listed in the index file. False by default.
- [`setInterstitialMediaSelectionCriteria(_:forMediaCharacteristic:)`](setinterstitialmediaselectioncriteria(__formediacharacteristic_)~962d2b.md) — Sets media selection on interstitials for this asset
