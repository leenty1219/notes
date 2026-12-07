---
title: "historicalBytes"
path: /documentation/corenfc/nfciso7816tag/historicalbytes
url: https://developer.apple.com/documentation/corenfc/nfciso7816tag/historicalbytes
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# historicalBytes

*Instance Property*

The historical bytes extracted from the Type A Answer To Select response.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
var historicalBytes: Data? { get }
```

## See Also

### Getting Tag Information

- [`initialSelectedAID`](initialselectedaid.md) — A hexadecimal string of the application identifier for the tag selected by the reader session when discovering new tags.
- [`identifier`](identifier.md) — The unique hardware identifier of the tag.
- [`applicationData`](applicationdata.md) — The application data bytes extracted from the Type B Answer To Request response.
- [`proprietaryApplicationDataCoding`](proprietaryapplicationdatacoding.md) — A Boolean value that indicates whether the application data follows proprietary data coding.
