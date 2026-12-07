---
title: "ASImportableCredential.CustomFields"
path: /documentation/authenticationservices/asimportablecredential/customfields
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential/customfields
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableCredential.CustomFields

*Structure*

A representation of CustomFields as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html)

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct CustomFields
```

## Topics

### Initializers

- [`init(id:label:fields:)`](customfields/init(id_label_fields_)~50d750.md)

### Instance Properties

- [`fields`](customfields/fields.md) — The collection of fields in this section.
- [`id`](customfields/id.md) — Optional: Unique identifier for this section of custom fields.
- [`label`](customfields/label.md) — Optional: A descriptive title for this section of custom fields.

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
