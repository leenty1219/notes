---
title: "creationDate"
path: /documentation/avfoundation/avcomposition/creationdate
url: https://developer.apple.com/documentation/avfoundation/avcomposition/creationdate
kind: property
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# creationDate

*Instance Property*

A metadata item that indicates the asset’s creation date.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var creationDate: AVMetadataItem? { get }
```

## Discussion

If the asset contains metadata that the framework can convert to an [`NSDate`](../../foundation/nsdate.md), you can retrieve it from the metadata item using its [`dateValue`](../avmetadataitem/datevalue.md) property. Otherwise, you retrieve it as a string by using the metadata item’s [`stringValue`](../avmetadataitem/stringvalue.md) property.

This property value is `nil` if no creation date metadata exists.

## See Also

### Accessing metadata

- [`metadata`](metadata.md) — An array of metadata items for all metadata identifiers for which a value is available.
- [`commonMetadata`](commonmetadata.md) — The metadata items an asset contains for common metadata identifiers that provide a value.
- [`availableMetadataFormats`](availablemetadataformats.md) — The metadata formats this asset contains.
- [`metadata(forFormat:)`](metadata(forformat_)~5ca7e9.md) — Returns an array of metadata items from the container with the specified format.
- [`lyrics`](lyrics.md) — The lyrics of the asset in a language suitable for the current locale.
