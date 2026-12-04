---
title: "CNContactPickerDelegate"
path: /documentation/contactsui/cncontactpickerdelegate
url: https://developer.apple.com/documentation/contactsui/cncontactpickerdelegate
kind: protocol
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# CNContactPickerDelegate

*Protocol*

The methods that you implement to respond to contact-picker user events.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
protocol CNContactPickerDelegate : NSObjectProtocol
```

## Topics

### Responding to User Selections

- [`contactPicker(_:didSelect:)`](cncontactpickerdelegate/contactpicker(__didselect_)-7vcyc~9a0bef.md) — Called after a contact has been selected by the user.
- [`contactPicker(_:didSelect:)`](cncontactpickerdelegate/contactpicker(__didselect_)-1xfpt~f65fc8.md) — Called when a property of the contact has been selected by the user.
- [`contactPicker(_:didSelect:)`](cncontactpickerdelegate/contactpicker(__didselect_)-5neeo~13e421.md) — Called after contacts have been selected by the user.
- [`contactPicker(_:didSelectContactProperties:)`](cncontactpickerdelegate/contactpicker(__didselectcontactproperties_)~78ea3b.md) — Called after contact properties have been selected by the user.

### Dismissing the Picker Interface

- [`contactPickerDidCancel(_:)`](cncontactpickerdelegate/contactpickerdidcancel(__)~debcaa.md) — In iOS, called when the user taps Cancel.
- [`contactPickerWillClose(_:)`](cncontactpickerdelegate/contactpickerwillclose(__)~5e1d20.md) — In macOS, called when the contact picker’s popover is about to close.
- [`contactPickerDidClose(_:)`](cncontactpickerdelegate/contactpickerdidclose(__)~a2d5c0.md) — In macOS, called when the contact picker’s popover has closed.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Related Documentation

- [`delegate`](cncontactpicker/delegate.md) — The picker delegate to be notified when the user chooses a contact.
- [`delegate`](cncontactpickerviewcontroller/delegate.md) — The delegate to be notified when the user selects a contact or a property.

### Responding to Picker Interactions

- [`delegate`](cncontactpicker/delegate.md) — The picker delegate to be notified when the user chooses a contact.
