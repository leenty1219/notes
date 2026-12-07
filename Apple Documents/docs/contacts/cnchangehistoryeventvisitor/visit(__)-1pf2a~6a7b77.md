---
title: "visit(_:)"
path: /documentation/contacts/cnchangehistoryeventvisitor/visit(_:)-1pf2a
url: https://developer.apple.com/documentation/contacts/cnchangehistoryeventvisitor/visit(_:)-1pf2a
kind: method
module: Contacts
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# visit(_:)

*Instance Method*

Tells the delegate that the user updated a contact.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
func visit(_ event: CNChangeHistoryUpdateContactEvent)
```

## Parameters

- `event`: The event object that represents a user updating a contact.

## Discussion

Inspect the contact in the event that the system provides and update your app’s cached data accordingly.

## See Also

### Updating contacts

- [`visit(_:)`](visit(__)-9w73y~eec8d8.md) — Tells the delegate that the user added a contact.
- [`visit(_:)`](visit(__)-ci4z~11ebe5.md) — Tells the delegate that the user deleted a contact.
