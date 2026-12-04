---
title: "NFCFeliCaPollingTimeSlot"
path: /documentation/corenfc/nfcfelicapollingtimeslot
url: https://developer.apple.com/documentation/corenfc/nfcfelicapollingtimeslot
kind: enum
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCFeliCaPollingTimeSlot

*Enumeration*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
enum NFCFeliCaPollingTimeSlot
```

## Topics

### Enumeration Cases

- [`NFCFeliCaPollingTimeSlot.max1`](nfcfelicapollingtimeslot/max1.md)
- [`NFCFeliCaPollingTimeSlot.max16`](nfcfelicapollingtimeslot/max16.md)
- [`NFCFeliCaPollingTimeSlot.max2`](nfcfelicapollingtimeslot/max2.md)
- [`NFCFeliCaPollingTimeSlot.max4`](nfcfelicapollingtimeslot/max4.md)
- [`NFCFeliCaPollingTimeSlot.max8`](nfcfelicapollingtimeslot/max8.md)

### Initializers

- [`init(rawValue:)`](nfcfelicapollingtimeslot/init(rawvalue_)~856649.md)

### Type Properties

- [`PollingTimeSlotMax1`](nfcfelicapollingtimeslot/pollingtimeslotmax1.md) — A constant that indicates a maximum of one slot. *(deprecated)*
- [`PollingTimeSlotMax16`](nfcfelicapollingtimeslot/pollingtimeslotmax16.md) — A constant that indicates a maximum of sixteen slots. *(deprecated)*
- [`PollingTimeSlotMax2`](nfcfelicapollingtimeslot/pollingtimeslotmax2.md) — A constant that indicates a maximum of two slots. *(deprecated)*
- [`PollingTimeSlotMax4`](nfcfelicapollingtimeslot/pollingtimeslotmax4.md) — A constant that indicates a maximum of four slots. *(deprecated)*
- [`PollingTimeSlotMax8`](nfcfelicapollingtimeslot/pollingtimeslotmax8.md) — A constant that indicates a maximum of eight slots. *(deprecated)*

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
- [`NFCFeliCaPollingRequestCode`](nfcfelicapollingrequestcode.md)
- [`NFCISO15693RequestFlag`](nfciso15693requestflag.md)
- [`NFCISO15693ResponseFlag`](nfciso15693responseflag.md)
- [`NFCVASResponse.ErrorCode`](nfcvasresponse/errorcode.md)
- [`NFCVASCommandConfiguration.Mode`](nfcvascommandconfiguration/mode-swift.enum.md)
