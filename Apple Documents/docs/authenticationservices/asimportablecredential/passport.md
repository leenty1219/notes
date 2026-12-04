---
title: "ASImportableCredential.Passport"
path: /documentation/authenticationservices/asimportablecredential/passport
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential/passport
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableCredential.Passport

*Structure*

A representation of Passport as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html) This represents a passport document.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct Passport
```

## Topics

### Initializers

- [`init(issuingCountry:passportType:passportNumber:nationalIdentificationNumber:nationality:fullName:birthDate:birthPlace:sex:issueDate:expiryDate:issuingAuthority:)`](passport/init(issuingcountry_passporttype_passportnumber_nationalidentificationnumber_nationality_fullname_birthdate_birthplace_s~79c94c.md)

### Instance Properties

- [`birthDate`](passport/birthdate.md)
- [`birthPlace`](passport/birthplace.md)
- [`expiryDate`](passport/expirydate.md)
- [`fullName`](passport/fullname.md)
- [`issueDate`](passport/issuedate.md)
- [`issuingAuthority`](passport/issuingauthority.md)
- [`issuingCountry`](passport/issuingcountry.md)
- [`nationalIdentificationNumber`](passport/nationalidentificationnumber.md)
- [`nationality`](passport/nationality.md)
- [`passportNumber`](passport/passportnumber.md)
- [`passportType`](passport/passporttype.md)
- [`sex`](passport/sex.md)

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
