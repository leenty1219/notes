---
title: "identifier"
path: /documentation/corenfc/nfciso15693tag/identifier
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/identifier
kind: property
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# identifier

*Instance Property*

The unique hardware identifier of the tag.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
var identifier: Data { get }
```

## Discussion

The [`identifier`](identifier.md) data is in big-endian byte order.

## See Also

### Getting Tag Information

- [`icManufacturerCode`](icmanufacturercode.md) — The IC manufacturer code of the tag.
- [`icSerialNumber`](icserialnumber.md) — The IC serial number assigned to the tag by the manufacturer.
