---
title: "parentGroup"
path: /documentation/contactsui/cncontactviewcontroller/parentgroup
url: https://developer.apple.com/documentation/contactsui/cncontactviewcontroller/parentgroup
kind: property
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# parentGroup

*Instance Property*

The group in which to add a new contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
var parentGroup: CNGroup? { get set }
```

## Discussion

If you do not set this property, the view controller adds a new contact to the default group.

## See Also

### Configuring the Contact’s Relationships

- [`parentContainer`](parentcontainer.md) — The container in which to add a new contact.
