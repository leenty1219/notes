---
title: "eccVersion"
path: /documentation/coreimage/cidatamatrixcodedescriptor/eccversion-swift.property
url: https://developer.apple.com/documentation/coreimage/cidatamatrixcodedescriptor/eccversion-swift.property
kind: property
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# eccVersion

*Instance Property*

The error correction version of the Data Matrix code symbol.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
var eccVersion: CIDataMatrixCodeDescriptor.ECCVersion { get }
```

## Discussion

The possible error correction version are enumerated in [`CIDataMatrixCodeDescriptor.ECCVersion`](eccversion-swift.enum.md). Any symbol with an even number of rows and columns will be ECC 200.

## See Also

### Examining a Descriptor

- [`errorCorrectedPayload`](errorcorrectedpayload-swift.property.md) — The error-corrected payload containing the data encoded in the Data Matrix code symbol.
- [`rowCount`](rowcount-swift.property.md) — The number of rows in the Data Matrix code symbol.
- [`columnCount`](columncount-swift.property.md) — The number of columns in the Data Matrix code symbol.
