---
title: "contactPickerDidClose(_:)"
path: /documentation/contactsui/cncontactpickerdelegate/contactpickerdidclose(_:)
url: https://developer.apple.com/documentation/contactsui/cncontactpickerdelegate/contactpickerdidclose(_:)
kind: method
module: Contacts UI
platforms: "macOS 10.11+"
---

# contactPickerDidClose(_:)

*Instance Method*

In macOS, called when the contact picker’s popover has closed.

**Availability:** macOS 10.11+

```swift
optional func contactPickerDidClose(_ picker: CNContactPicker)
```

## Parameters

- `picker`: The contact picker popover to be closed.

## See Also

### Dismissing the Picker Interface

- [`contactPickerDidCancel(_:)`](contactpickerdidcancel(__)~debcaa.md) — In iOS, called when the user taps Cancel.
- [`contactPickerWillClose(_:)`](contactpickerwillclose(__)~5e1d20.md) — In macOS, called when the contact picker’s popover is about to close.
