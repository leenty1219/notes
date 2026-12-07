---
title: "icManufacturerCode"
path: /documentation/corenfc/nfciso15693tag/icmanufacturercode
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/icmanufacturercode
kind: property
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# icManufacturerCode

*Instance Property*

The IC manufacturer code of the tag.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
var icManufacturerCode: Int { get }
```

## Discussion

The IC manufacturer code comes from bits 49 through 56 of the [`identifier`](identifier.md) data, in accordance with ISO/IEC 7816-6:2004.

## See Also

### Getting Tag Information

- [`icSerialNumber`](icserialnumber.md) — The IC serial number assigned to the tag by the manufacturer.
- [`identifier`](identifier.md) — The unique hardware identifier of the tag.
