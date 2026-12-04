---
title: "allowsEditing"
path: /documentation/contactsui/cncontactviewcontroller/allowsediting
url: https://developer.apple.com/documentation/contactsui/cncontactviewcontroller/allowsediting
kind: property
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# allowsEditing

*Instance Property*

Determines whether the user can edit the contact’s information.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
var allowsEditing: Bool { get set }
```

## Discussion

By default, the value of this property is [`true`](../../swift/true.md). All properties are visible when editing a contact.

## See Also

### Customizing Contact Card

- [`allowsActions`](allowsactions.md) — Determines whether to display buttons for actions such as sending a text message or initiating a FaceTime call.
- [`shouldShowLinkedContacts`](shouldshowlinkedcontacts.md) — Determines whether to display data from contacts that are linked to the contact being displayed.
