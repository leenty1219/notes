---
title: "allowsActions"
path: /documentation/contactsui/cncontactviewcontroller/allowsactions
url: https://developer.apple.com/documentation/contactsui/cncontactviewcontroller/allowsactions
kind: property
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# allowsActions

*Instance Property*

Determines whether to display buttons for actions such as sending a text message or initiating a FaceTime call.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
var allowsActions: Bool { get set }
```

## Discussion

By default the value of this property is [`true`](../../swift/true.md).

## See Also

### Customizing Contact Card

- [`allowsEditing`](allowsediting.md) — Determines whether the user can edit the contact’s information.
- [`shouldShowLinkedContacts`](shouldshowlinkedcontacts.md) — Determines whether to display data from contacts that are linked to the contact being displayed.
