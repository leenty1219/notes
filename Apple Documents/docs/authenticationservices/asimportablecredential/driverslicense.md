---
title: "ASImportableCredential.DriversLicense"
path: /documentation/authenticationservices/asimportablecredential/driverslicense
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential/driverslicense
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableCredential.DriversLicense

*Structure*

A representation of DriversLicense as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html)

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct DriversLicense
```

## Topics

### Initializers

- [`init(fullName:birthDate:issueDate:expiryDate:issuingAuthority:territory:country:licenseNumber:licenseClass:)`](driverslicense/init(fullname_birthdate_issuedate_expirydate_issuingauthority_territory_country_licensenumber_licenseclass_)~a95f24.md)

### Instance Properties

- [`birthDate`](driverslicense/birthdate.md)
- [`country`](driverslicense/country.md)
- [`expiryDate`](driverslicense/expirydate.md)
- [`fullName`](driverslicense/fullname.md)
- [`issueDate`](driverslicense/issuedate.md)
- [`issuingAuthority`](driverslicense/issuingauthority.md)
- [`licenseClass`](driverslicense/licenseclass.md)
- [`licenseNumber`](driverslicense/licensenumber.md)
- [`territory`](driverslicense/territory.md)

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
