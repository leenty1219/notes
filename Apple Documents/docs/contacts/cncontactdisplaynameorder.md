---
title: "CNContactDisplayNameOrder"
path: /documentation/contacts/cncontactdisplaynameorder
url: https://developer.apple.com/documentation/contacts/cncontactdisplaynameorder
kind: enum
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNContactDisplayNameOrder

*Enumeration*

The formatting orders for contact names component.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
enum CNContactDisplayNameOrder
```

## Topics

### Constants

- [`CNContactDisplayNameOrder.userDefault`](cncontactdisplaynameorder/userdefault.md) — Display name order by user default.
- [`CNContactDisplayNameOrder.givenNameFirst`](cncontactdisplaynameorder/givennamefirst.md) — Display name order by given name first.
- [`CNContactDisplayNameOrder.familyNameFirst`](cncontactdisplaynameorder/familynamefirst.md) — Display name order by family name first.

### Initializers

- [`init(rawValue:)`](cncontactdisplaynameorder/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting format information

- [`delimiter(for:)`](cncontactformatter/delimiter(for_)~ff70af.md) — Returns the delimiter to use between name components.
- [`nameOrder(for:)`](cncontactformatter/nameorder(for_)~571040.md) — Returns the display name order.
