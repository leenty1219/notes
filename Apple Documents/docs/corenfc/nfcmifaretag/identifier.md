---
title: "identifier"
path: /documentation/corenfc/nfcmifaretag/identifier
url: https://developer.apple.com/documentation/corenfc/nfcmifaretag/identifier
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

- [`mifareFamily`](mifarefamily.md) — The MIFARE product family identifier for the tag.
- [`NFCMiFareFamily`](../nfcmifarefamily.md) — Identifiers for the MIFARE product families.
- [`historicalBytes`](historicalbytes.md) — The historical bytes extracted from an Answer To Select response.
