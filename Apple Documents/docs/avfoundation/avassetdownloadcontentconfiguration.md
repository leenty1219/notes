---
title: "AVAssetDownloadContentConfiguration"
path: /documentation/avfoundation/avassetdownloadcontentconfiguration
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadcontentconfiguration
kind: class
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 10.0+"
---

# AVAssetDownloadContentConfiguration

*Class*

A configuration object that contains variant qualifiers and media options.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 10.0+

```swift
class AVAssetDownloadContentConfiguration
```

## Topics

### Accessing configuration details

- [`variantQualifiers`](avassetdownloadcontentconfiguration/variantqualifiers.md) — The variant qualifiers for this configuration.
- [`AVAssetVariantQualifier`](avassetvariantqualifier.md) — An object that represents an HTTP Live Streaming asset variant.
- [`mediaSelections`](avassetdownloadcontentconfiguration/mediaselections.md) — The media selections of an asset that a task downloads.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Accessing configuration details

- [`artworkData`](avassetdownloadconfiguration/artworkdata.md) — A data value that represents the asset’s artwork.
- [`primaryContentConfiguration`](avassetdownloadconfiguration/primarycontentconfiguration.md) — The configuration for the primary content that the task downloads.
- [`auxiliaryContentConfigurations`](avassetdownloadconfiguration/auxiliarycontentconfigurations.md) — The configuration for the auxiliary content that the task downloads.
- [`optimizesAuxiliaryContentConfigurations`](avassetdownloadconfiguration/optimizesauxiliarycontentconfigurations.md) — A Boolean value that indicates whether the task optimizes auxiliary content selection.
- [`downloadsInterstitialAssets`](avassetdownloadconfiguration/downloadsinterstitialassets.md) — Download interstitial assets as listed in the index file. False by default.
- [`setInterstitialMediaSelectionCriteria(_:forMediaCharacteristic:)`](avassetdownloadconfiguration/setinterstitialmediaselectioncriteria(__formediacharacteristic_)~962d2b.md) — Sets media selection on interstitials for this asset
