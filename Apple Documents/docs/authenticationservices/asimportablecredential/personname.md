---
title: "ASImportableCredential.PersonName"
path: /documentation/authenticationservices/asimportablecredential/personname
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential/personname
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableCredential.PersonName

*Structure*

A representation of PersonName as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html) This represents a person’s name.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct PersonName
```

## Topics

### Initializers

- [`init(title:given:givenInformal:given2:surnamePrefix:surname:surname2:credentials:generation:)`](personname/init(title_given_giveninformal_given2_surnameprefix_surname_surname2_credentials_generation_)~9bdd98.md)

### Instance Properties

- [`credentials`](personname/credentials.md)
- [`generation`](personname/generation.md)
- [`given`](personname/given.md)
- [`given2`](personname/given2.md)
- [`givenInformal`](personname/giveninformal.md)
- [`surname`](personname/surname.md)
- [`surname2`](personname/surname2.md)
- [`surnamePrefix`](personname/surnameprefix.md)
- [`title`](personname/title.md)

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
