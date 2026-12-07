---
title: "predicateForContainers(withIdentifiers:)"
path: /documentation/contacts/cncontainer/predicateforcontainers(withidentifiers:)
url: https://developer.apple.com/documentation/contacts/cncontainer/predicateforcontainers(withidentifiers:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# predicateForContainers(withIdentifiers:)

*Type Method*

Returns a predicate to find the containers with the specified identifiers.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func predicateForContainers(withIdentifiers identifiers: [String]) -> NSPredicate
```

## Parameters

- `identifiers`: The container identifiers to be matched.

## Return Value

A predicate that can be used to fetch containers from [`CNContactStore`](../cncontactstore.md).

## See Also

### Generating Search Predicates for Containers

- [`predicateForContainerOfContact(withIdentifier:)`](predicateforcontainerofcontact(withidentifier_)~011805.md) — Returns a predicate to find the container of the specified contact.
- [`predicateForContainerOfGroup(withIdentifier:)`](predicateforcontainerofgroup(withidentifier_)~33d245.md) — Returns a predicate to find the container of the specified group.
