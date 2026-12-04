---
title: "visitAddSubgroup(_:)"
path: /documentation/contacts/cnchangehistoryeventvisitor/visitaddsubgroup(_:)
url: https://developer.apple.com/documentation/contacts/cnchangehistoryeventvisitor/visitaddsubgroup(_:)
kind: method
module: Contacts
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# visitAddSubgroup(_:)

*Instance Method*

Tells the delegate that the user added a subgroup to a group.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
optional func visitAddSubgroup(_ event: CNChangeHistoryAddSubgroupToGroupEvent)
```

## Parameters

- `event`: The event object that represents a user adding a subgroup to a group.

## Discussion

Inspect the group and subgroup in the event that the system provides and update your app’s cached data accordingly.

## See Also

### Updating subgroups

- [`visitRemoveSubgroup(_:)`](visitremovesubgroup(__)~3361fb.md) — Tells the delegate that the user removed a subgroup from a group.
