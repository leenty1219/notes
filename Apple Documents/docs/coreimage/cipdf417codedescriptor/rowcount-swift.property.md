---
title: "rowCount"
path: /documentation/coreimage/cipdf417codedescriptor/rowcount-swift.property
url: https://developer.apple.com/documentation/coreimage/cipdf417codedescriptor/rowcount-swift.property
kind: property
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# rowCount

*Instance Property*

The number of rows in the PDF417 code symbol.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
var rowCount: Int { get }
```

## Discussion

Valid row count values are from 3 to 90.

## See Also

### Examining a Descriptor

- [`errorCorrectedPayload`](errorcorrectedpayload-swift.property.md) — The error-corrected payload containing the data encoded in the PDF417 code symbol.
- [`isCompact`](iscompact-swift.property.md) — A boolean value telling if the PDF417 code is compact.
- [`columnCount`](columncount-swift.property.md) — The number of columns in the PDF417 code symbol.
