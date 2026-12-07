---
title: "isUnifiedWithContact(withIdentifier:)"
path: /documentation/contacts/cncontact/isunifiedwithcontact(withidentifier:)
url: https://developer.apple.com/documentation/contacts/cncontact/isunifiedwithcontact(withidentifier:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# isUnifiedWithContact(withIdentifier:)

*Instance Method*

Returns a Boolean indicating whether the current contact is a unified contact and includes a contact with the specified identifier.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
func isUnifiedWithContact(withIdentifier contactIdentifier: String) -> Bool
```

## Parameters

- `contactIdentifier`: An identifier for an existing contact. If this string is empty, the method returns [`false`](../../swift/false.md).

## Return Value

[`true`](../../swift/true.md) if the current contact is a unified contact and if `contactIdentifier` represents one of the contacts that contributes to the unified information; otherwise, [`false`](../../swift/false.md).

## See Also

### Comparing Contacts

- [`descriptorForAllComparatorKeys()`](descriptorforallcomparatorkeys().md) — Fetches all the keys required for the contact sort comparator.
- [`comparator(forNameSortOrder:)`](comparator(fornamesortorder_)~aa9240.md) — Returns a comparator to sort contacts with the specified order.
- [`CNContactSortOrder`](../cncontactsortorder.md) — Indicates the sorting order for contacts.
