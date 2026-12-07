---
title: "NFCFeliCaPollingRequestCode"
path: /documentation/corenfc/nfcfelicapollingrequestcode
url: https://developer.apple.com/documentation/corenfc/nfcfelicapollingrequestcode
kind: enum
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCFeliCaPollingRequestCode

*Enumeration*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
enum NFCFeliCaPollingRequestCode
```

## Topics

### Enumeration Cases

- [`NFCFeliCaPollingRequestCode.communicationPerformance`](nfcfelicapollingrequestcode/communicationperformance.md)
- [`NFCFeliCaPollingRequestCode.noRequest`](nfcfelicapollingrequestcode/norequest.md)
- [`NFCFeliCaPollingRequestCode.systemCode`](nfcfelicapollingrequestcode/systemcode.md)

### Initializers

- [`init(rawValue:)`](nfcfelicapollingrequestcode/init(rawvalue_)~856649.md)

### Type Properties

- [`PollingRequestCodeCommunicationPerformance`](nfcfelicapollingrequestcode/pollingrequestcodecommunicationperformance.md) — A code that indicates a communication performance request. *(deprecated)*
- [`PollingRequestCodeNoRequest`](nfcfelicapollingrequestcode/pollingrequestcodenorequest.md) — A code that indicates no request. *(deprecated)*
- [`PollingRequestCodeSystemCode`](nfcfelicapollingrequestcode/pollingrequestcodesystemcode.md) — A code that indicates a system code request. *(deprecated)*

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

- [`NFCFeliCaEncryptionId`](nfcfelicaencryptionid.md)
- [`NFCFeliCaPollingTimeSlot`](nfcfelicapollingtimeslot.md)
- [`NFCISO15693RequestFlag`](nfciso15693requestflag.md)
- [`NFCISO15693ResponseFlag`](nfciso15693responseflag.md)
- [`NFCVASResponse.ErrorCode`](nfcvasresponse/errorcode.md)
- [`NFCVASCommandConfiguration.Mode`](nfcvascommandconfiguration/mode-swift.enum.md)
