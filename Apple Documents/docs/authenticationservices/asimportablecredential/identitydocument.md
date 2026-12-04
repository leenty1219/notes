---
title: "ASImportableCredential.IdentityDocument"
path: /documentation/authenticationservices/asimportablecredential/identitydocument
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential/identitydocument
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableCredential.IdentityDocument

*Structure*

A representation of IdentityDocument as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html) This represents any kind of document that can be used for identification.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct IdentityDocument
```

## Topics

### Initializers

- [`init(issuingCountry:documentNumber:identificationNumber:nationality:fullName:birthDate:birthPlace:sex:issueDate:expiryDate:issuingAuthority:)`](identitydocument/init(issuingcountry_documentnumber_identificationnumber_nationality_fullname_birthdate_birthplace_sex_issuedate_expiryda~755226.md)

### Instance Properties

- [`birthDate`](identitydocument/birthdate.md)
- [`birthPlace`](identitydocument/birthplace.md)
- [`documentNumber`](identitydocument/documentnumber.md)
- [`expiryDate`](identitydocument/expirydate.md)
- [`fullName`](identitydocument/fullname.md)
- [`identificationNumber`](identitydocument/identificationnumber.md)
- [`issueDate`](identitydocument/issuedate.md)
- [`issuingAuthority`](identitydocument/issuingauthority.md)
- [`issuingCountry`](identitydocument/issuingcountry.md)
- [`nationality`](identitydocument/nationality.md)
- [`sex`](identitydocument/sex.md)

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
