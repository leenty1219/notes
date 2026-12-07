---
title: "applicationData"
path: /documentation/corenfc/nfciso7816tag/applicationdata
url: https://developer.apple.com/documentation/corenfc/nfciso7816tag/applicationdata
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# applicationData

*Instance Property*

The application data bytes extracted from the Type B Answer To Request response.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
var applicationData: Data? { get }
```

## See Also

### Getting Tag Information

- [`initialSelectedAID`](initialselectedaid.md) — A hexadecimal string of the application identifier for the tag selected by the reader session when discovering new tags.
- [`identifier`](identifier.md) — The unique hardware identifier of the tag.
- [`historicalBytes`](historicalbytes.md) — The historical bytes extracted from the Type A Answer To Select response.
- [`proprietaryApplicationDataCoding`](proprietaryapplicationdatacoding.md) — A Boolean value that indicates whether the application data follows proprietary data coding.
