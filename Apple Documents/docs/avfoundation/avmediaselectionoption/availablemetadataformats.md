---
title: "availableMetadataFormats"
path: /documentation/avfoundation/avmediaselectionoption/availablemetadataformats
url: https://developer.apple.com/documentation/avfoundation/avmediaselectionoption/availablemetadataformats
kind: property
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# availableMetadataFormats

*Instance Property*

The metadata formats that contain metadata associated with the option.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var availableMetadataFormats: [String] { get }
```

## Discussion

The array contains `NSString` objects, each representing a metadata format that contains metadata associated with the option (for example, ID3, iTunes metadata, and so on).

## See Also

### Managing metadata

- [`commonMetadata`](commonmetadata.md) — An array of metadata items for each common metadata key for which a value is available.
- [`metadata(forFormat:)`](metadata(forformat_)~5ca7e9.md) — Returns an array of metadata items—one for each metadata item in the container of a given format.
