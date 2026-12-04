---
title: "typeNameFormat"
path: /documentation/corenfc/nfcndefpayload/typenameformat
url: https://developer.apple.com/documentation/corenfc/nfcndefpayload/typenameformat
kind: property
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# typeNameFormat

*Instance Property*

The Type Name Format field of the payload, as defined by the NDEF specification.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
var typeNameFormat: NFCTypeNameFormat { get set }
```

## Mentioned in

- [Adding Support for Background Tag Reading](../adding-support-for-background-tag-reading.md)

## See Also

### Getting Information About a Payload Record

- [`identifier`](identifier.md) — The identifier of the payload, as defined by the NDEF specification.
- [`payload`](payload.md) — The payload, as defined by the NDEF specification.
- [`type`](type.md) — The type of the payload, as defined by the NDEF specification.
- [`NFCTypeNameFormat`](../nfctypenameformat.md) — The Type Name Format values that specify the content type for the payload data in an NFC NDEF message.
