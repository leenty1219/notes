---
title: "NFCMiFareFamily"
path: /documentation/corenfc/nfcmifarefamily
url: https://developer.apple.com/documentation/corenfc/nfcmifarefamily
kind: enum
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCMiFareFamily

*Enumeration*

Identifiers for the MIFARE product families.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
enum NFCMiFareFamily
```

## Topics

### Product Families

- [`NFCMiFareFamily.unknown`](nfcmifarefamily/unknown.md) — An identifier that indicates a compatible ISO14443 Type A tag.
- [`NFCMiFareFamily.ultralight`](nfcmifarefamily/ultralight.md) — An identifier that indicates the MIFARE Ultralight® product family.
- [`NFCMiFareFamily.plus`](nfcmifarefamily/plus.md) — An identifier that indicates the MIFARE Plus® product family.
- [`NFCMiFareFamily.desfire`](nfcmifarefamily/desfire.md) — An identifier that indicates the MIFARE® DESFire® product family.

### Initializers

- [`init(rawValue:)`](nfcmifarefamily/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting Tag Information

- [`mifareFamily`](nfcmifaretag/mifarefamily.md) — The MIFARE product family identifier for the tag.
- [`identifier`](nfcmifaretag/identifier.md) — The unique hardware identifier of the tag.
- [`historicalBytes`](nfcmifaretag/historicalbytes.md) — The historical bytes extracted from an Answer To Select response.
