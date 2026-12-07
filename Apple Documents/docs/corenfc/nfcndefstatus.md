---
title: "NFCNDEFStatus"
path: /documentation/corenfc/nfcndefstatus
url: https://developer.apple.com/documentation/corenfc/nfcndefstatus
kind: enum
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCNDEFStatus

*Enumeration*

Constants that indicate status for an NDEF tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
enum NFCNDEFStatus
```

## Topics

### Statuses

- [`NFCNDEFStatus.notSupported`](nfcndefstatus/notsupported.md) — A status indicating that that tag isn’t an NDEF-formatted tag.
- [`NFCNDEFStatus.readOnly`](nfcndefstatus/readonly.md) — A status indicating that the tag supports reading NDEF message data only.
- [`NFCNDEFStatus.readWrite`](nfcndefstatus/readwrite.md) — A status indicating that the tag supports reading and writing NDEF message data.

### Initializers

- [`init(rawValue:)`](nfcndefstatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the Tag Status

- [`isAvailable`](nfcndeftag/isavailable.md) — A Boolean value that determines whether the NDEF tag is available in the current reader session.
- [`queryNDEFStatus(completionHandler:)`](nfcndeftag/queryndefstatus(completionhandler_)~9341b0.md) — Asks the reader session for the NDEF support status of the tag.
