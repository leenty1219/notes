---
title: "contactPicker(_:didSelectContactProperties:)"
path: /documentation/contactsui/cncontactpickerdelegate/contactpicker(_:didselectcontactproperties:)
url: https://developer.apple.com/documentation/contactsui/cncontactpickerdelegate/contactpicker(_:didselectcontactproperties:)
kind: method
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# contactPicker(_:didSelectContactProperties:)

*Instance Method*

Called after contact properties have been selected by the user.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
optional func contactPicker(_ picker: CNContactPickerViewController, didSelectContactProperties contactProperties: [CNContactProperty])
```

## Parameters

- `picker`: The contact picker where the selection was made.
- `contactProperties`: The selected contact properties.

## Discussion

This delegate method is invoked when the user selects more than one property. Implementing this method configures the picker for multi-selection.

## See Also

### Responding to User Selections

- [`contactPicker(_:didSelect:)`](contactpicker(__didselect_)-7vcyc~9a0bef.md) — Called after a contact has been selected by the user.
- [`contactPicker(_:didSelect:)`](contactpicker(__didselect_)-1xfpt~f65fc8.md) — Called when a property of the contact has been selected by the user.
- [`contactPicker(_:didSelect:)`](contactpicker(__didselect_)-5neeo~13e421.md) — Called after contacts have been selected by the user.
