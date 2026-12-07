---
title: "initialSelectedAID"
path: /documentation/corenfc/nfciso7816tag/initialselectedaid
url: https://developer.apple.com/documentation/corenfc/nfciso7816tag/initialselectedaid
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# initialSelectedAID

*Instance Property*

A hexadecimal string of the application identifier for the tag selected by the reader session when discovering new tags.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
var initialSelectedAID: String { get }
```

## Discussion

The value matches one of the entries in the [`ISO7816 application identifiers for NFC Tag Reader Session`](../../bundleresources/entitlements/com.apple.developer.nfc.readersession.iso7816.select-identifiers.md) information property list key.

## See Also

### Getting Tag Information

- [`identifier`](identifier.md) — The unique hardware identifier of the tag.
- [`historicalBytes`](historicalbytes.md) — The historical bytes extracted from the Type A Answer To Select response.
- [`applicationData`](applicationdata.md) — The application data bytes extracted from the Type B Answer To Request response.
- [`proprietaryApplicationDataCoding`](proprietaryapplicationdatacoding.md) — A Boolean value that indicates whether the application data follows proprietary data coding.
