---
title: "CNContactSortOrder"
path: /documentation/contacts/cncontactsortorder
url: https://developer.apple.com/documentation/contacts/cncontactsortorder
kind: enum
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNContactSortOrder

*Enumeration*

Indicates the sorting order for contacts.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
enum CNContactSortOrder
```

## Overview

The value [`CNContactSortOrder.userDefault`](cncontactsortorder/userdefault.md) is the user’s preferred sort order.

## Topics

### Sort Orders

- [`CNContactSortOrder.none`](cncontactsortorder/none.md) — No sorting order.
- [`CNContactSortOrder.userDefault`](cncontactsortorder/userdefault.md) — The user’s default sorting order.
- [`CNContactSortOrder.givenName`](cncontactsortorder/givenname.md) — Sorting contacts by given name.
- [`CNContactSortOrder.familyName`](cncontactsortorder/familyname.md) — Sorting contacts by family name.

### Initializers

- [`init(rawValue:)`](cncontactsortorder/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Comparing Contacts

- [`descriptorForAllComparatorKeys()`](cncontact/descriptorforallcomparatorkeys().md) — Fetches all the keys required for the contact sort comparator.
- [`comparator(forNameSortOrder:)`](cncontact/comparator(fornamesortorder_)~aa9240.md) — Returns a comparator to sort contacts with the specified order.
- [`isUnifiedWithContact(withIdentifier:)`](cncontact/isunifiedwithcontact(withidentifier_)~05f04d.md) — Returns a Boolean indicating whether the current contact is a unified contact and includes a contact with the specified identifier.
