---
title: "predicateForGroupsInContainer(withIdentifier:)"
path: /documentation/contacts/cngroup/predicateforgroupsincontainer(withidentifier:)
url: https://developer.apple.com/documentation/contacts/cngroup/predicateforgroupsincontainer(withidentifier:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# predicateForGroupsInContainer(withIdentifier:)

*Type Method*

Returns a predicate to find groups in the specified container.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func predicateForGroupsInContainer(withIdentifier containerIdentifier: String) -> NSPredicate
```

## Parameters

- `containerIdentifier`: The container identifier to be matched.

## Return Value

A predicate that you can use to fetch groups from [`CNContactStore`](../cncontactstore.md).

## See Also

### Generating Search Predicates for Groups

- [`predicateForGroups(withIdentifiers:)`](predicateforgroups(withidentifiers_)~76b7d9.md) — Returns a predicate to find groups with the specified identifiers.
- [`predicateForSubgroupsInGroup(withIdentifier:)`](predicateforsubgroupsingroup(withidentifier_)~ce07a2.md) — Returns a predicate to find subgroups in the specified parent group.
