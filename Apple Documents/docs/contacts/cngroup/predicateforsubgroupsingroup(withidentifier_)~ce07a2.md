---
title: "predicateForSubgroupsInGroup(withIdentifier:)"
path: /documentation/contacts/cngroup/predicateforsubgroupsingroup(withidentifier:)
url: https://developer.apple.com/documentation/contacts/cngroup/predicateforsubgroupsingroup(withidentifier:)
kind: method
module: Contacts
platforms: "macOS 10.11+"
---

# predicateForSubgroupsInGroup(withIdentifier:)

*Type Method*

Returns a predicate to find subgroups in the specified parent group.

**Availability:** macOS 10.11+

```swift
class func predicateForSubgroupsInGroup(withIdentifier parentGroupIdentifier: String) -> NSPredicate
```

## Parameters

- `parentGroupIdentifier`: The parent group to be matched.

## Return Value

A predicate that you can use to fetch subgroup information from [`CNContactStore`](../cncontactstore.md).

## See Also

### Generating Search Predicates for Groups

- [`predicateForGroups(withIdentifiers:)`](predicateforgroups(withidentifiers_)~76b7d9.md) — Returns a predicate to find groups with the specified identifiers.
- [`predicateForGroupsInContainer(withIdentifier:)`](predicateforgroupsincontainer(withidentifier_)~d9a177.md) — Returns a predicate to find groups in the specified container.
