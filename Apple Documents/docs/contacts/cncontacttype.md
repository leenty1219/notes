---
title: "CNContactType"
path: /documentation/contacts/cncontacttype
url: https://developer.apple.com/documentation/contacts/cncontacttype
kind: enum
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNContactType

*Enumeration*

The types a contact can be.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
enum CNContactType
```

## Topics

### Constants

- [`CNContactType.person`](cncontacttype/person.md) — The contact is a person.
- [`CNContactType.organization`](cncontacttype/organization.md) — The contact is an Organization.

### Initializers

- [`init(rawValue:)`](cncontacttype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Identifying the Contact

- [`identifier`](cncontact/identifier.md) — A value that uniquely identifies a contact on the device.
- [`contactType`](cncontact/contacttype.md) — An enum identifying the contact type.
