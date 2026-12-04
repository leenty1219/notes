---
title: "payload"
path: /documentation/corenfc/nfcndefpayload/payload
url: https://developer.apple.com/documentation/corenfc/nfcndefpayload/payload
kind: property
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# payload

*Instance Property*

The payload, as defined by the NDEF specification.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
var payload: Data { get set }
```

## See Also

### Getting Information About a Payload Record

- [`identifier`](identifier.md) — The identifier of the payload, as defined by the NDEF specification.
- [`type`](type.md) — The type of the payload, as defined by the NDEF specification.
- [`typeNameFormat`](typenameformat.md) — The Type Name Format field of the payload, as defined by the NDEF specification.
- [`NFCTypeNameFormat`](../nfctypenameformat.md) — The Type Name Format values that specify the content type for the payload data in an NFC NDEF message.
