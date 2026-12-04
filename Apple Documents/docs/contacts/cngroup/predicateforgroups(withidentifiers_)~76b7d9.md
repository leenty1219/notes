---
title: "predicateForGroups(withIdentifiers:)"
path: /documentation/contacts/cngroup/predicateforgroups(withidentifiers:)
url: https://developer.apple.com/documentation/contacts/cngroup/predicateforgroups(withidentifiers:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# predicateForGroups(withIdentifiers:)

*Type Method*

Returns a predicate to find groups with the specified identifiers.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func predicateForGroups(withIdentifiers identifiers: [String]) -> NSPredicate
```

## Parameters

- `identifiers`: The group identifiers to be matched.

## Return Value

A predicate that can be used to fetch groups from [`CNContactStore`](../cncontactstore.md).

## See Also

### Generating Search Predicates for Groups

- [`predicateForGroupsInContainer(withIdentifier:)`](predicateforgroupsincontainer(withidentifier_)~d9a177.md) — Returns a predicate to find groups in the specified container.
- [`predicateForSubgroupsInGroup(withIdentifier:)`](predicateforsubgroupsingroup(withidentifier_)~ce07a2.md) — Returns a predicate to find subgroups in the specified parent group.
