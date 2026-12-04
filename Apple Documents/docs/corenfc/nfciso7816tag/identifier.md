---
title: "identifier"
path: /documentation/corenfc/nfciso7816tag/identifier
url: https://developer.apple.com/documentation/corenfc/nfciso7816tag/identifier
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# identifier

*Instance Property*

The unique hardware identifier of the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
var identifier: Data { get }
```

## Discussion

The [`identifier`](identifier.md) data is in big-endian byte order.

## See Also

### Getting Tag Information

- [`initialSelectedAID`](initialselectedaid.md) — A hexadecimal string of the application identifier for the tag selected by the reader session when discovering new tags.
- [`historicalBytes`](historicalbytes.md) — The historical bytes extracted from the Type A Answer To Select response.
- [`applicationData`](applicationdata.md) — The application data bytes extracted from the Type B Answer To Request response.
- [`proprietaryApplicationDataCoding`](proprietaryapplicationdatacoding.md) — A Boolean value that indicates whether the application data follows proprietary data coding.
