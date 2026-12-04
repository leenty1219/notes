---
title: "ASImportableCredential.Address"
path: /documentation/authenticationservices/asimportablecredential/address
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential/address
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableCredential.Address

*Structure*

A representation of Address as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html) This represents a physical address.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct Address
```

## Topics

### Initializers

- [`init(streetAddress:postalCode:city:territory:country:telephone:)`](address/init(streetaddress_postalcode_city_territory_country_telephone_)~4542da.md)

### Instance Properties

- [`city`](address/city.md)
- [`country`](address/country.md)
- [`postalCode`](address/postalcode.md)
- [`streetAddress`](address/streetaddress.md)
- [`telephone`](address/telephone.md)
- [`territory`](address/territory.md)

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
