---
title: "icSerialNumber"
path: /documentation/corenfc/nfciso15693tag/icserialnumber
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/icserialnumber
kind: property
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# icSerialNumber

*Instance Property*

The IC serial number assigned to the tag by the manufacturer.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
var icSerialNumber: Data { get }
```

## Discussion

The IC serial number comes from bits 1 through 48 of the [`identifier`](identifier.md) data and is in big-endian byte order.

## See Also

### Getting Tag Information

- [`icManufacturerCode`](icmanufacturercode.md) — The IC manufacturer code of the tag.
- [`identifier`](identifier.md) — The unique hardware identifier of the tag.
