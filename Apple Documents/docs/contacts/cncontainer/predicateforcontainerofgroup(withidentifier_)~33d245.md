---
title: "predicateForContainerOfGroup(withIdentifier:)"
path: /documentation/contacts/cncontainer/predicateforcontainerofgroup(withidentifier:)
url: https://developer.apple.com/documentation/contacts/cncontainer/predicateforcontainerofgroup(withidentifier:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# predicateForContainerOfGroup(withIdentifier:)

*Type Method*

Returns a predicate to find the container of the specified group.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func predicateForContainerOfGroup(withIdentifier groupIdentifier: String) -> NSPredicate
```

## Parameters

- `groupIdentifier`: The group identifier to be matched.

## Return Value

A predicate that can be used to fetch a container from [`CNContactStore`](../cncontactstore.md).

## See Also

### Generating Search Predicates for Containers

- [`predicateForContainerOfContact(withIdentifier:)`](predicateforcontainerofcontact(withidentifier_)~011805.md) — Returns a predicate to find the container of the specified contact.
- [`predicateForContainers(withIdentifiers:)`](predicateforcontainers(withidentifiers_)~011478.md) — Returns a predicate to find the containers with the specified identifiers.
