---
title: "visit(_:)"
path: /documentation/contacts/cnchangehistoryeventvisitor/visit(_:)-ve62
url: https://developer.apple.com/documentation/contacts/cnchangehistoryeventvisitor/visit(_:)-ve62
kind: method
module: Contacts
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# visit(_:)

*Instance Method*

Tells the delegate that the user added a group.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
optional func visit(_ event: CNChangeHistoryAddGroupEvent)
```

## Parameters

- `event`: The event object that represents a user adding a group.

## Discussion

Inspect the group in the event that the system provides and update your app’s cached data accordingly.

## See Also

### Updating groups

- [`visit(_:)`](visit(__)-23p9h~588908.md) — Tells the delegate that the user updated a group.
- [`visit(_:)`](visit(__)-82duo~4b9a2d.md) — Tells the delegate that the user deleted a group.
