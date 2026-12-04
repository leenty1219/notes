---
title: "predicateForContacts(matching:)"
path: /documentation/contacts/cncontact/predicateforcontacts(matching:)
url: https://developer.apple.com/documentation/contacts/cncontact/predicateforcontacts(matching:)
kind: method
module: Contacts
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+, watchOS 4.0+"
---

# predicateForContacts(matching:)

*Type Method*

Returns a predicate to find the contacts whose phone number matches the specified value.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+, watchOS 4.0+

```swift
class func predicateForContacts(matching phoneNumber: CNPhoneNumber) -> NSPredicate
```

## Parameters

- `phoneNumber`: The phone number to be matched.

## Return Value

A predicate that you can use to fetch contacts from [`CNContactStore`](../cncontactstore.md).

## See Also

### Getting Search Predicates

- [`predicateForContacts(matchingName:)`](predicateforcontacts(matchingname_)~985f13.md) — Returns a predicate to find the contacts matching the specified name.
- [`predicateForContacts(withIdentifiers:)`](predicateforcontacts(withidentifiers_)~f3ffb8.md) — Returns a predicate to find the contacts matching the specified identifiers.
- [`predicateForContactsInGroup(withIdentifier:)`](predicateforcontactsingroup(withidentifier_)~72956a.md) — Returns a predicate to find the contacts that are members in the specified group.
- [`predicateForContactsInContainer(withIdentifier:)`](predicateforcontactsincontainer(withidentifier_)~b88ae8.md) — Returns a predicate to find the contacts in the specified container.
- [`predicateForContacts(matchingEmailAddress:)`](predicateforcontacts(matchingemailaddress_)~ec0b88.md) — Returns a predicate to find the contacts whose email address matches the specified value.
