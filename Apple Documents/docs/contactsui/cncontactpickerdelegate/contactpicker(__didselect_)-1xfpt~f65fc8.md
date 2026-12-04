---
title: "contactPicker(_:didSelect:)"
path: /documentation/contactsui/cncontactpickerdelegate/contactpicker(_:didselect:)-1xfpt
url: https://developer.apple.com/documentation/contactsui/cncontactpickerdelegate/contactpicker(_:didselect:)-1xfpt
kind: method
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# contactPicker(_:didSelect:)

*Instance Method*

Called when a property of the contact has been selected by the user.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
optional func contactPicker(_ picker: CNContactPickerViewController, didSelect contactProperty: CNContactProperty)
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

```swift
optional func contactPicker(_ picker: CNContactPicker, didSelect contactProperty: CNContactProperty)
```
*Platforms: macOS*

## Parameters

- `picker`: The contact picker where the selection was made.
- `contactProperty`: The selected contact property.

## Discussion

This delegate method ia called when the user selects a single property of the contact.

## See Also

### Responding to User Selections

- [`contactPicker(_:didSelect:)`](contactpicker(__didselect_)-7vcyc~9a0bef.md) — Called after a contact has been selected by the user.
- [`contactPicker(_:didSelect:)`](contactpicker(__didselect_)-5neeo~13e421.md) — Called after contacts have been selected by the user.
- [`contactPicker(_:didSelectContactProperties:)`](contactpicker(__didselectcontactproperties_)~78ea3b.md) — Called after contact properties have been selected by the user.
