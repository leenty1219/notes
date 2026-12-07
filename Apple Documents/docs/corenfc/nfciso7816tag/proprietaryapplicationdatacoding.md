---
title: "proprietaryApplicationDataCoding"
path: /documentation/corenfc/nfciso7816tag/proprietaryapplicationdatacoding
url: https://developer.apple.com/documentation/corenfc/nfciso7816tag/proprietaryapplicationdatacoding
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# proprietaryApplicationDataCoding

*Instance Property*

A Boolean value that indicates whether the application data follows proprietary data coding.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
var proprietaryApplicationDataCoding: Bool { get }
```

## Discussion

If the value is [`false`](../../swift/false.md), data in the [`applicationData`](applicationdata.md) property follows the ISO14443-3 specification.

## See Also

### Getting Tag Information

- [`initialSelectedAID`](initialselectedaid.md) — A hexadecimal string of the application identifier for the tag selected by the reader session when discovering new tags.
- [`identifier`](identifier.md) — The unique hardware identifier of the tag.
- [`historicalBytes`](historicalbytes.md) — The historical bytes extracted from the Type A Answer To Select response.
- [`applicationData`](applicationdata.md) — The application data bytes extracted from the Type B Answer To Request response.
