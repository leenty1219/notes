---
title: "EncryptionId"
path: /documentation/corenfc/encryptionid
url: https://developer.apple.com/documentation/corenfc/encryptionid
kind: typealias
module: Core NFC
platforms: "iOS 13.0+ (deprecated 14.0), iPadOS 13.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0)"
---

# EncryptionId

*Type Alias*

Encryption identifiers indicating the type of encryption algorithm used in the response of a Request Service V2 command.

**Availability:** iOS 13.0+ (deprecated 14.0), iPadOS 13.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0)

```swift
typealias EncryptionId = NFCFeliCaEncryptionId
```

## Topics

### Identifiers

- [`aes`](nfcfelicaencryptionid/aes-swift.type.property.md) — An identifier that indicates the Advanced Encryption Standard (AES) encryption algorithm. *(deprecated)*
- [`aes_des`](nfcfelicaencryptionid/aes_des-swift.type.property.md) — An identifier that indicates the Data Encryption Standard (DES) encryption algorithm. *(deprecated)*

## See Also

### Requesting Services

- [`requestService(nodeCodeList:completionHandler:)`](nfcfelicatag/requestservice(nodecodelist_completionhandler_)~3115f2.md) — Sends the Request Service command, as defined by the FeliCa card specification, to the tag.
- [`requestServiceV2(nodeCodeList:completionHandler:)`](nfcfelicatag/requestservicev2(nodecodelist_completionhandler_)~401946.md) — Sends the Request Service V2 command, as defined by the FeliCa card specification, to the tag.
