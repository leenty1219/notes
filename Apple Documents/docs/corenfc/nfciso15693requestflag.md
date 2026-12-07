---
title: "NFCISO15693RequestFlag"
path: /documentation/corenfc/nfciso15693requestflag
url: https://developer.apple.com/documentation/corenfc/nfciso15693requestflag
kind: struct
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# NFCISO15693RequestFlag

*Structure*

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
struct NFCISO15693RequestFlag
```

## Topics

### Initializers

- [`init(rawValue:)`](nfciso15693requestflag/init(rawvalue_)~856649.md)

### Type Properties

- [`RequestFlagAddress`](nfciso15693requestflag/requestflagaddress.md) — A bit mask value that turns on the address flag. *(deprecated)*
- [`RequestFlagDualSubCarriers`](nfciso15693requestflag/requestflagdualsubcarriers.md) — A bit mask value that turns on the subcarrier flag. *(deprecated)*
- [`RequestFlagHighDataRate`](nfciso15693requestflag/requestflaghighdatarate.md) — A bit mask value that turns on the high data rate flag. *(deprecated)*
- [`RequestFlagOption`](nfciso15693requestflag/requestflagoption.md) — A bit mask value that turns on the option flag. *(deprecated)*
- [`RequestFlagProtocolExtension`](nfciso15693requestflag/requestflagprotocolextension.md) — A bit mask value that turns on the protocol extension flag. *(deprecated)*
- [`RequestFlagSelect`](nfciso15693requestflag/requestflagselect.md) — A bit mask value that turns on the select flag. *(deprecated)*
- [`address`](nfciso15693requestflag/address.md)
- [`commandSpecificBit8`](nfciso15693requestflag/commandspecificbit8.md)
- [`dualSubCarriers`](nfciso15693requestflag/dualsubcarriers.md)
- [`highDataRate`](nfciso15693requestflag/highdatarate.md)
- [`option`](nfciso15693requestflag/option.md)
- [`protocolExtension`](nfciso15693requestflag/protocolextension.md)
- [`select`](nfciso15693requestflag/select.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Enumerations

- [`NFCFeliCaEncryptionId`](nfcfelicaencryptionid.md)
- [`NFCFeliCaPollingRequestCode`](nfcfelicapollingrequestcode.md)
- [`NFCFeliCaPollingTimeSlot`](nfcfelicapollingtimeslot.md)
- [`NFCISO15693ResponseFlag`](nfciso15693responseflag.md)
- [`NFCVASResponse.ErrorCode`](nfcvasresponse/errorcode.md)
- [`NFCVASCommandConfiguration.Mode`](nfcvascommandconfiguration/mode-swift.enum.md)
