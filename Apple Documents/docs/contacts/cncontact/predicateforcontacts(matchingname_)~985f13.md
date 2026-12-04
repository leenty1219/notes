---
title: "predicateForContacts(matchingName:)"
path: /documentation/contacts/cncontact/predicateforcontacts(matchingname:)
url: https://developer.apple.com/documentation/contacts/cncontact/predicateforcontacts(matchingname:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# predicateForContacts(matchingName:)

*Type Method*

Returns a predicate to find the contacts matching the specified name.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func predicateForContacts(matchingName name: String) -> NSPredicate
```

## Parameters

- `name`: The contact name to be matched.

## Return Value

A predicate that you can use to fetch contacts from [`CNContactStore`](../cncontactstore.md).

## Discussion

The name can contain any number of words.

## See Also

### Getting Search Predicates

- [`predicateForContacts(withIdentifiers:)`](predicateforcontacts(withidentifiers_)~f3ffb8.md) — Returns a predicate to find the contacts matching the specified identifiers.
- [`predicateForContactsInGroup(withIdentifier:)`](predicateforcontactsingroup(withidentifier_)~72956a.md) — Returns a predicate to find the contacts that are members in the specified group.
- [`predicateForContactsInContainer(withIdentifier:)`](predicateforcontactsincontainer(withidentifier_)~b88ae8.md) — Returns a predicate to find the contacts in the specified container.
- [`predicateForContacts(matching:)`](predicateforcontacts(matching_)~4fe766.md) — Returns a predicate to find the contacts whose phone number matches the specified value.
- [`predicateForContacts(matchingEmailAddress:)`](predicateforcontacts(matchingemailaddress_)~ec0b88.md) — Returns a predicate to find the contacts whose email address matches the specified value.
