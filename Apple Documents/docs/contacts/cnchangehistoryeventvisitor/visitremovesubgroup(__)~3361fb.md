---
title: "visitRemoveSubgroup(_:)"
path: /documentation/contacts/cnchangehistoryeventvisitor/visitremovesubgroup(_:)
url: https://developer.apple.com/documentation/contacts/cnchangehistoryeventvisitor/visitremovesubgroup(_:)
kind: method
module: Contacts
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# visitRemoveSubgroup(_:)

*Instance Method*

Tells the delegate that the user removed a subgroup from a group.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
optional func visitRemoveSubgroup(_ event: CNChangeHistoryRemoveSubgroupFromGroupEvent)
```

## Parameters

- `event`: The event object that represents a user removing a subgroup from a group.

## Discussion

Inspect the group and subgroup in the event that the system provides and update your app’s cached data accordingly.

## See Also

### Updating subgroups

- [`visitAddSubgroup(_:)`](visitaddsubgroup(__)~608d18.md) — Tells the delegate that the user added a subgroup to a group.
