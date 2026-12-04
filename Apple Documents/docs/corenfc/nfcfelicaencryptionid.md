---
title: "NFCFeliCaEncryptionId"
path: /documentation/corenfc/nfcfelicaencryptionid
url: https://developer.apple.com/documentation/corenfc/nfcfelicaencryptionid
kind: enum
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCFeliCaEncryptionId

*Enumeration*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
enum NFCFeliCaEncryptionId
```

## Topics

### Enumeration Cases

- [`NFCFeliCaEncryptionId.AES`](nfcfelicaencryptionid/aes-swift.enum.case.md)
- [`NFCFeliCaEncryptionId.AES_DES`](nfcfelicaencryptionid/aes_des-swift.enum.case.md)

### Initializers

- [`init(rawValue:)`](nfcfelicaencryptionid/init(rawvalue_)~856649.md)

### Type Properties

- [`aes`](nfcfelicaencryptionid/aes-swift.type.property.md) — An identifier that indicates the Advanced Encryption Standard (AES) encryption algorithm. *(deprecated)*
- [`aes_des`](nfcfelicaencryptionid/aes_des-swift.type.property.md) — An identifier that indicates the Data Encryption Standard (DES) encryption algorithm. *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enumerations

- [`NFCFeliCaPollingRequestCode`](nfcfelicapollingrequestcode.md)
- [`NFCFeliCaPollingTimeSlot`](nfcfelicapollingtimeslot.md)
- [`NFCISO15693RequestFlag`](nfciso15693requestflag.md)
- [`NFCISO15693ResponseFlag`](nfciso15693responseflag.md)
- [`NFCVASResponse.ErrorCode`](nfcvasresponse/errorcode.md)
- [`NFCVASCommandConfiguration.Mode`](nfcvascommandconfiguration/mode-swift.enum.md)
