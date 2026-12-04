---
title: "predicateForContactsInGroup(withIdentifier:)"
path: /documentation/contacts/cncontact/predicateforcontactsingroup(withidentifier:)
url: https://developer.apple.com/documentation/contacts/cncontact/predicateforcontactsingroup(withidentifier:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# predicateForContactsInGroup(withIdentifier:)

*Type Method*

Returns a predicate to find the contacts that are members in the specified group.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func predicateForContactsInGroup(withIdentifier groupIdentifier: String) -> NSPredicate
```

## Parameters

- `groupIdentifier`: The group identifier to be matched.

## Return Value

A predicate that can be used to fetch contacts from [`CNContactStore`](../cncontactstore.md).

## See Also

### Getting Search Predicates

- [`predicateForContacts(matchingName:)`](predicateforcontacts(matchingname_)~985f13.md) — Returns a predicate to find the contacts matching the specified name.
- [`predicateForContacts(withIdentifiers:)`](predicateforcontacts(withidentifiers_)~f3ffb8.md) — Returns a predicate to find the contacts matching the specified identifiers.
- [`predicateForContactsInContainer(withIdentifier:)`](predicateforcontactsincontainer(withidentifier_)~b88ae8.md) — Returns a predicate to find the contacts in the specified container.
- [`predicateForContacts(matching:)`](predicateforcontacts(matching_)~4fe766.md) — Returns a predicate to find the contacts whose phone number matches the specified value.
- [`predicateForContacts(matchingEmailAddress:)`](predicateforcontacts(matchingemailaddress_)~ec0b88.md) — Returns a predicate to find the contacts whose email address matches the specified value.
