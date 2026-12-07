---
title: "visitRemoveMember(_:)"
path: /documentation/contacts/cnchangehistoryeventvisitor/visitremovemember(_:)
url: https://developer.apple.com/documentation/contacts/cnchangehistoryeventvisitor/visitremovemember(_:)
kind: method
module: Contacts
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# visitRemoveMember(_:)

*Instance Method*

Tells the delegate that the user removed a contact from a group.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
optional func visitRemoveMember(_ event: CNChangeHistoryRemoveMemberFromGroupEvent)
```

## Parameters

- `event`: The event object that represents a user removing a contact from a group.

## Discussion

Inspect the group and contact in the event that the system provides and update your app’s cached data accordingly.

## See Also

### Updating contacts in groups

- [`visitAddMember(_:)`](visitaddmember(__)~7b8197.md) — Tells the delegate that the user added a contact to a group.
