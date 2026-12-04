---
title: "CNContactFormatterStyle"
path: /documentation/contacts/cncontactformatterstyle
url: https://developer.apple.com/documentation/contacts/cncontactformatterstyle
kind: enum
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNContactFormatterStyle

*Enumeration*

The formatting styles for contact names.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
enum CNContactFormatterStyle
```

## Topics

### Constants

- [`CNContactFormatterStyle.fullName`](cncontactformatterstyle/fullname.md) — Combines the contact name components into a full name.
- [`CNContactFormatterStyle.phoneticFullName`](cncontactformatterstyle/phoneticfullname.md) — Combines the contact phonetic name components into a phonetic full name.

### Initializers

- [`init(rawValue:)`](cncontactformatterstyle/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Specifying the formatting style

- [`style`](cncontactformatter/style.md) — The formatting style for the contact name.
