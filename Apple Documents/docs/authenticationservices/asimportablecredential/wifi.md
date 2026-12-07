---
title: "ASImportableCredential.WiFi"
path: /documentation/authenticationservices/asimportablecredential/wifi
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential/wifi
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableCredential.WiFi

*Structure*

A representation of Wi-Fi Passphrase as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html) This represents a credential for a WiFi network..

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct WiFi
```

## Topics

### Initializers

- [`init(ssid:networkSecurityType:passphrase:hidden:)`](wifi/init(ssid_networksecuritytype_passphrase_hidden_)~758b3d.md)

### Instance Properties

- [`hidden`](wifi/hidden.md)
- [`networkSecurityType`](wifi/networksecuritytype.md)
- [`passphrase`](wifi/passphrase.md)
- [`ssid`](wifi/ssid.md)

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
