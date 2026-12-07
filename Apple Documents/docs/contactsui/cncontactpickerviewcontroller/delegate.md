---
title: "delegate"
path: /documentation/contactsui/cncontactpickerviewcontroller/delegate
url: https://developer.apple.com/documentation/contactsui/cncontactpickerviewcontroller/delegate
kind: property
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# delegate

*Instance Property*

The delegate to be notified when the user selects a contact or a property.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
weak var delegate: (any CNContactPickerDelegate)? { get set }
```

## See Also

### Responding to User Interactions

- [`CNContactPickerDelegate`](../cncontactpickerdelegate.md) — The methods that you implement to respond to contact-picker user events.
