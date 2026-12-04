---
title: "contactPickerDidCancel(_:)"
path: /documentation/contactsui/cncontactpickerdelegate/contactpickerdidcancel(_:)
url: https://developer.apple.com/documentation/contactsui/cncontactpickerdelegate/contactpickerdidcancel(_:)
kind: method
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# contactPickerDidCancel(_:)

*Instance Method*

In iOS, called when the user taps Cancel.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
optional func contactPickerDidCancel(_ picker: CNContactPickerViewController)
```

## Parameters

- `picker`: The contact picker in which the selection was made.

## Discussion

The picker is dismissed automatically after a contact or property is picked.

## See Also

### Dismissing the Picker Interface

- [`contactPickerWillClose(_:)`](contactpickerwillclose(__)~5e1d20.md) — In macOS, called when the contact picker’s popover is about to close.
- [`contactPickerDidClose(_:)`](contactpickerdidclose(__)~a2d5c0.md) — In macOS, called when the contact picker’s popover has closed.
