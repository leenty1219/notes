---
title: "comparator(forNameSortOrder:)"
path: /documentation/contacts/cncontact/comparator(fornamesortorder:)
url: https://developer.apple.com/documentation/contacts/cncontact/comparator(fornamesortorder:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# comparator(forNameSortOrder:)

*Type Method*

Returns a comparator to sort contacts with the specified order.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func comparator(forNameSortOrder sortOrder: CNContactSortOrder) -> Comparator
```

## Parameters

- `sortOrder`: The preferred sort order, such as by given name.

## Return Value

A comparator to order contacts.

## See Also

### Comparing Contacts

- [`descriptorForAllComparatorKeys()`](descriptorforallcomparatorkeys().md) — Fetches all the keys required for the contact sort comparator.
- [`isUnifiedWithContact(withIdentifier:)`](isunifiedwithcontact(withidentifier_)~05f04d.md) — Returns a Boolean indicating whether the current contact is a unified contact and includes a contact with the specified identifier.
- [`CNContactSortOrder`](../cncontactsortorder.md) — Indicates the sorting order for contacts.
