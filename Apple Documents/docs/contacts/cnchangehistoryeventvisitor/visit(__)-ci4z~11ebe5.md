---
title: "visit(_:)"
path: /documentation/contacts/cnchangehistoryeventvisitor/visit(_:)-ci4z
url: https://developer.apple.com/documentation/contacts/cnchangehistoryeventvisitor/visit(_:)-ci4z
kind: method
module: Contacts
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# visit(_:)

*Instance Method*

Tells the delegate that the user deleted a contact.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
func visit(_ event: CNChangeHistoryDeleteContactEvent)
```

## Parameters

- `event`: The event object that represents a user deleting a contact.

## Discussion

Inspect the contact identifier in the event that the system provides and update your app’s cached data accordingly.

## See Also

### Updating contacts

- [`visit(_:)`](visit(__)-9w73y~eec8d8.md) — Tells the delegate that the user added a contact.
- [`visit(_:)`](visit(__)-1pf2a~6a7b77.md) — Tells the delegate that the user updated a contact.
