---
title: "parentContainer"
path: /documentation/contactsui/cncontactviewcontroller/parentcontainer
url: https://developer.apple.com/documentation/contactsui/cncontactviewcontroller/parentcontainer
kind: property
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# parentContainer

*Instance Property*

The container in which to add a new contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
var parentContainer: CNContainer? { get set }
```

## Discussion

If you do not set this property, the view controller adds a new contact to the default container.

## See Also

### Configuring the Contact’s Relationships

- [`parentGroup`](parentgroup.md) — The group in which to add a new contact.
