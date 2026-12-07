---
title: "historicalBytes"
path: /documentation/corenfc/nfcmifaretag/historicalbytes
url: https://developer.apple.com/documentation/corenfc/nfcmifaretag/historicalbytes
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# historicalBytes

*Instance Property*

The historical bytes extracted from an Answer To Select response.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
var historicalBytes: Data? { get }
```

## See Also

### Getting Tag Information

- [`mifareFamily`](mifarefamily.md) — The MIFARE product family identifier for the tag.
- [`NFCMiFareFamily`](../nfcmifarefamily.md) — Identifiers for the MIFARE product families.
- [`identifier`](identifier.md) — The unique hardware identifier of the tag.
