---
title: "NFCVASCommandConfiguration.Mode"
path: /documentation/corenfc/nfcvascommandconfiguration/mode-swift.enum
url: https://developer.apple.com/documentation/corenfc/nfcvascommandconfiguration/mode-swift.enum
kind: enum
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCVASCommandConfiguration.Mode

*Enumeration*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
enum Mode
```

## Topics

### Enumeration Cases

- [`NFCVASCommandConfiguration.Mode.normal`](mode-swift.enum/normal.md)
- [`NFCVASCommandConfiguration.Mode.urlOnly`](mode-swift.enum/urlonly.md)

### Initializers

- [`init(rawValue:)`](mode-swift.enum/init(rawvalue_)~856649.md)

### Type Properties

- [`VASModeNormal`](mode-swift.enum/vasmodenormal.md) — A constant that indicates the Full VAS Protocol mode. *(deprecated)*
- [`VASModeURLOnly`](mode-swift.enum/vasmodeurlonly.md) *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enumerations

- [`NFCFeliCaEncryptionId`](../nfcfelicaencryptionid.md)
- [`NFCFeliCaPollingRequestCode`](../nfcfelicapollingrequestcode.md)
- [`NFCFeliCaPollingTimeSlot`](../nfcfelicapollingtimeslot.md)
- [`NFCISO15693RequestFlag`](../nfciso15693requestflag.md)
- [`NFCISO15693ResponseFlag`](../nfciso15693responseflag.md)
- [`NFCVASResponse.ErrorCode`](../nfcvasresponse/errorcode.md)
