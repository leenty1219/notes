---
title: "NFCVASResponse.ErrorCode"
path: /documentation/corenfc/nfcvasresponse/errorcode
url: https://developer.apple.com/documentation/corenfc/nfcvasresponse/errorcode
kind: enum
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCVASResponse.ErrorCode

*Enumeration*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
enum ErrorCode
```

## Topics

### Enumeration Cases

- [`NFCVASResponse.ErrorCode.dataNotActivated`](errorcode/datanotactivated.md)
- [`NFCVASResponse.ErrorCode.dataNotFound`](errorcode/datanotfound.md)
- [`NFCVASResponse.ErrorCode.incorrectData`](errorcode/incorrectdata.md)
- [`NFCVASResponse.ErrorCode.success`](errorcode/success.md)
- [`NFCVASResponse.ErrorCode.unsupportedApplicationVersion`](errorcode/unsupportedapplicationversion.md)
- [`NFCVASResponse.ErrorCode.userIntervention`](errorcode/userintervention.md)
- [`NFCVASResponse.ErrorCode.wrongLCField`](errorcode/wronglcfield.md)
- [`NFCVASResponse.ErrorCode.wrongParameters`](errorcode/wrongparameters.md)

### Initializers

- [`init(rawValue:)`](errorcode/init(rawvalue_)~856649.md)

### Type Properties

- [`VASErrorCodeDataNotActivated`](errorcode/vaserrorcodedatanotactivated.md) — A constant indicating that the data isn’t activated. *(deprecated)*
- [`VASErrorCodeDataNotFound`](errorcode/vaserrorcodedatanotfound.md) — A constant indicating that data wasn’t found. *(deprecated)*
- [`VASErrorCodeIncorrectData`](errorcode/vaserrorcodeincorrectdata.md) — A constant indicating that the data is incorrect. *(deprecated)*
- [`VASErrorCodeSuccess`](errorcode/vaserrorcodesuccess.md) — A constant indicating that the `GET VAS DATA` command was successful. *(deprecated)*
- [`VASErrorCodeUnsupportedApplicationVersion`](errorcode/vaserrorcodeunsupportedapplicationversion.md) — A constant indicating an unsupported application version. *(deprecated)*
- [`VASErrorCodeUserIntervention`](errorcode/vaserrorcodeuserintervention.md) — A constant indicating that the tag requires user intervention. *(deprecated)*
- [`VASErrorCodeWrongLCField`](errorcode/vaserrorcodewronglcfield.md) — A constant indicating that the value in the Length Count field is wrong. *(deprecated)*
- [`VASErrorCodeWrongParameters`](errorcode/vaserrorcodewrongparameters.md) — A constant indicating that VAS command parameters are wrong. *(deprecated)*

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
- [`NFCVASCommandConfiguration.Mode`](../nfcvascommandconfiguration/mode-swift.enum.md)
