---
title: "predicateForContacts(withIdentifiers:)"
path: /documentation/contacts/cncontact/predicateforcontacts(withidentifiers:)
url: https://developer.apple.com/documentation/contacts/cncontact/predicateforcontacts(withidentifiers:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# predicateForContacts(withIdentifiers:)

*Type Method*

Returns a predicate to find the contacts matching the specified identifiers.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func predicateForContacts(withIdentifiers identifiers: [String]) -> NSPredicate
```

## Parameters

- `identifiers`: Contact identifiers to be matched.

## Mentioned in

- [Accessing the contact store](../accessing-the-contact-store.md)

## Return Value

A predicate that can be used to fetch contacts from [`CNContactStore`](../cncontactstore.md).

## See Also

### Getting Search Predicates

- [`predicateForContacts(matchingName:)`](predicateforcontacts(matchingname_)~985f13.md) — Returns a predicate to find the contacts matching the specified name.
- [`predicateForContactsInGroup(withIdentifier:)`](predicateforcontactsingroup(withidentifier_)~72956a.md) — Returns a predicate to find the contacts that are members in the specified group.
- [`predicateForContactsInContainer(withIdentifier:)`](predicateforcontactsincontainer(withidentifier_)~b88ae8.md) — Returns a predicate to find the contacts in the specified container.
- [`predicateForContacts(matching:)`](predicateforcontacts(matching_)~4fe766.md) — Returns a predicate to find the contacts whose phone number matches the specified value.
- [`predicateForContacts(matchingEmailAddress:)`](predicateforcontacts(matchingemailaddress_)~ec0b88.md) — Returns a predicate to find the contacts whose email address matches the specified value.
