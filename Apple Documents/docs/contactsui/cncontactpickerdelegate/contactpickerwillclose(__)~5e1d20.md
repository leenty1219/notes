---
title: "contactPickerWillClose(_:)"
path: /documentation/contactsui/cncontactpickerdelegate/contactpickerwillclose(_:)
url: https://developer.apple.com/documentation/contactsui/cncontactpickerdelegate/contactpickerwillclose(_:)
kind: method
module: Contacts UI
platforms: "macOS 10.11+"
---

# contactPickerWillClose(_:)

*Instance Method*

In macOS, called when the contact picker’s popover is about to close.

**Availability:** macOS 10.11+

```swift
optional func contactPickerWillClose(_ picker: CNContactPicker)
```

## Parameters

- `picker`: The contact picker popover to be closed.

## See Also

### Dismissing the Picker Interface

- [`contactPickerDidCancel(_:)`](contactpickerdidcancel(__)~debcaa.md) — In iOS, called when the user taps Cancel.
- [`contactPickerDidClose(_:)`](contactpickerdidclose(__)~a2d5c0.md) — In macOS, called when the contact picker’s popover has closed.
