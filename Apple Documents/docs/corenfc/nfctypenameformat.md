---
title: "NFCTypeNameFormat"
path: /documentation/corenfc/nfctypenameformat
url: https://developer.apple.com/documentation/corenfc/nfctypenameformat
kind: enum
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# NFCTypeNameFormat

*Enumeration*

The Type Name Format values that specify the content type for the payload data in an NFC NDEF message.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
enum NFCTypeNameFormat
```

## Topics

### Content Types

- [`NFCTypeNameFormat.absoluteURI`](nfctypenameformat/absoluteuri.md) — A type indicating that the payload contains a uniform resource identifier.
- [`NFCTypeNameFormat.empty`](nfctypenameformat/empty.md) — A type indicating that the payload contains no data.
- [`NFCTypeNameFormat.media`](nfctypenameformat/media.md) — A type indicating that the payload contains media data as defined by RFC 2046.
- [`NFCTypeNameFormat.nfcExternal`](nfctypenameformat/nfcexternal.md) — A type indicating that the payload contains NFC external type data.
- [`NFCTypeNameFormat.nfcWellKnown`](nfctypenameformat/nfcwellknown.md) — A type indicating that the payload contains well-known NFC record type data.
- [`NFCTypeNameFormat.unchanged`](nfctypenameformat/unchanged.md) — A type indicating that the payload is part of a series of records containing chunked data.
- [`NFCTypeNameFormat.unknown`](nfctypenameformat/unknown.md) — A type indicating that the payload data type is unknown.

### Initializers

- [`init(rawValue:)`](nfctypenameformat/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting Information About a Payload Record

- [`identifier`](nfcndefpayload/identifier.md) — The identifier of the payload, as defined by the NDEF specification.
- [`payload`](nfcndefpayload/payload.md) — The payload, as defined by the NDEF specification.
- [`type`](nfcndefpayload/type.md) — The type of the payload, as defined by the NDEF specification.
- [`typeNameFormat`](nfcndefpayload/typenameformat.md) — The Type Name Format field of the payload, as defined by the NDEF specification.
