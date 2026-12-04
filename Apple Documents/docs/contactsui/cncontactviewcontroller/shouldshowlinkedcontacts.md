---
title: "shouldShowLinkedContacts"
path: /documentation/contactsui/cncontactviewcontroller/shouldshowlinkedcontacts
url: https://developer.apple.com/documentation/contactsui/cncontactviewcontroller/shouldshowlinkedcontacts
kind: property
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# shouldShowLinkedContacts

*Instance Property*

Determines whether to display data from contacts that are linked to the contact being displayed.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
var shouldShowLinkedContacts: Bool { get set }
```

## Discussion

By default, the value of this property is [`false`](../../swift/false.md).

## See Also

### Customizing Contact Card

- [`allowsEditing`](allowsediting.md) — Determines whether the user can edit the contact’s information.
- [`allowsActions`](allowsactions.md) — Determines whether to display buttons for actions such as sending a text message or initiating a FaceTime call.
