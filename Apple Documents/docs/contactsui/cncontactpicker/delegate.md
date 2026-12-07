---
title: "delegate"
path: /documentation/contactsui/cncontactpicker/delegate
url: https://developer.apple.com/documentation/contactsui/cncontactpicker/delegate
kind: property
module: Contacts UI
platforms: "macOS 10.11+"
---

# delegate

*Instance Property*

The picker delegate to be notified when the user chooses a contact.

**Availability:** macOS 10.11+

```swift
weak var delegate: (any CNContactPickerDelegate)? { get set }
```

## See Also

### Responding to Picker Interactions

- [`CNContactPickerDelegate`](../cncontactpickerdelegate.md) — The methods that you implement to respond to contact-picker user events.
