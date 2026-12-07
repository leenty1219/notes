---
title: "predicateForContainerOfContact(withIdentifier:)"
path: /documentation/contacts/cncontainer/predicateforcontainerofcontact(withidentifier:)
url: https://developer.apple.com/documentation/contacts/cncontainer/predicateforcontainerofcontact(withidentifier:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# predicateForContainerOfContact(withIdentifier:)

*Type Method*

Returns a predicate to find the container of the specified contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func predicateForContainerOfContact(withIdentifier contactIdentifier: String) -> NSPredicate
```

## Parameters

- `contactIdentifier`: The contact identifier to be matched.

## Return Value

A predicate that can be used to fetch a container from [`CNContactStore`](../cncontactstore.md).

## Discussion

If the identifier is for a unified contact then this method returns an empty array. To fetch the containers of a unified contact, first fetch the linked contacts and then fetch the container of each linked contact.

## See Also

### Generating Search Predicates for Containers

- [`predicateForContainers(withIdentifiers:)`](predicateforcontainers(withidentifiers_)~011478.md) — Returns a predicate to find the containers with the specified identifiers.
- [`predicateForContainerOfGroup(withIdentifier:)`](predicateforcontainerofgroup(withidentifier_)~33d245.md) — Returns a predicate to find the container of the specified group.
