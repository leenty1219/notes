---
title: "contactPicker(_:didSelect:)"
path: /documentation/contactsui/cncontactpickerdelegate/contactpicker(_:didselect:)-5neeo
url: https://developer.apple.com/documentation/contactsui/cncontactpickerdelegate/contactpicker(_:didselect:)-5neeo
kind: method
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# contactPicker(_:didSelect:)

*Instance Method*

Called after contacts have been selected by the user.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
optional func contactPicker(_ picker: CNContactPickerViewController, didSelect contacts: [CNContact])
```

## Parameters

- `picker`: The contact picker where the selection was made.
- `contacts`: The selected contacts.

## Discussion

This delegate method is called when the user selects more than one contact. Implementing this method configures the picker for multi-selection.

## See Also

### Responding to User Selections

- [`contactPicker(_:didSelect:)`](contactpicker(__didselect_)-7vcyc~9a0bef.md) — Called after a contact has been selected by the user.
- [`contactPicker(_:didSelect:)`](contactpicker(__didselect_)-1xfpt~f65fc8.md) — Called when a property of the contact has been selected by the user.
- [`contactPicker(_:didSelectContactProperties:)`](contactpicker(__didselectcontactproperties_)~78ea3b.md) — Called after contact properties have been selected by the user.
