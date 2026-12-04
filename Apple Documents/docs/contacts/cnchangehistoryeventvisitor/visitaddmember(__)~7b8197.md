---
title: "visitAddMember(_:)"
path: /documentation/contacts/cnchangehistoryeventvisitor/visitaddmember(_:)
url: https://developer.apple.com/documentation/contacts/cnchangehistoryeventvisitor/visitaddmember(_:)
kind: method
module: Contacts
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# visitAddMember(_:)

*Instance Method*

Tells the delegate that the user added a contact to a group.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
optional func visitAddMember(_ event: CNChangeHistoryAddMemberToGroupEvent)
```

## Parameters

- `event`: The event object that represents a user adding a contact to a group.

## Discussion

Inspect the group and contact in the event that the system provides and update your app’s cached data accordingly.

## See Also

### Updating contacts in groups

- [`visitRemoveMember(_:)`](visitremovemember(__)~c2f6f8.md) — Tells the delegate that the user removed a contact from a group.
