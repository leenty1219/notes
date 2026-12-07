---
title: "delegate"
path: /documentation/contactsui/cncontactviewcontroller/delegate
url: https://developer.apple.com/documentation/contactsui/cncontactviewcontroller/delegate
kind: property
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# delegate

*Instance Property*

The delegate to be notified.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
weak var delegate: (any CNContactViewControllerDelegate)? { get set }
```

## Discussion

The notification is sent when the user selects a property, or when the contact view controller is dismissed by its parent.

## See Also

### Handling Interactions with the Interface

- [`CNContactViewControllerDelegate`](../cncontactviewcontrollerdelegate.md) — Methods you use to respond to user interactions with a contact view controller.
