---
title: "ASImportableCredential.APIKey"
path: /documentation/authenticationservices/asimportablecredential/apikey
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential/apikey
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableCredential.APIKey

*Structure*

A representation of APIKey as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html)

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct APIKey
```

## Topics

### Initializers

- [`init(key:userName:keyType:url:validFrom:expiryDate:)`](apikey/init(key_username_keytype_url_validfrom_expirydate_)~cdf604.md)

### Instance Properties

- [`expiryDate`](apikey/expirydate.md)
- [`key`](apikey/key.md)
- [`keyType`](apikey/keytype.md)
- [`url`](apikey/url.md)
- [`userName`](apikey/username.md) — When instantiating from JSON, this property will be populated from the “username” field.
- [`validFrom`](apikey/validfrom.md)

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
