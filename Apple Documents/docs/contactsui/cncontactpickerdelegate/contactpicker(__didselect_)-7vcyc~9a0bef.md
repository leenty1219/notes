---
title: "contactPicker(_:didSelect:)"
path: /documentation/contactsui/cncontactpickerdelegate/contactpicker(_:didselect:)-7vcyc
url: https://developer.apple.com/documentation/contactsui/cncontactpickerdelegate/contactpicker(_:didselect:)-7vcyc
kind: method
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# contactPicker(_:didSelect:)

*Instance Method*

Called after a contact has been selected by the user.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
optional func contactPicker(_ picker: CNContactPickerViewController, didSelect contact: CNContact)
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

```swift
optional func contactPicker(_ picker: CNContactPicker, didSelect contact: CNContact)
```
*Platforms: macOS*

## Parameters

- `picker`: The contact picker where the selection was made.
- `contact`: The selected contact.

## Discussion

This delegate method is called when the user selects a single contact.

## See Also

### Responding to User Selections

- [`contactPicker(_:didSelect:)`](contactpicker(__didselect_)-1xfpt~f65fc8.md) — Called when a property of the contact has been selected by the user.
- [`contactPicker(_:didSelect:)`](contactpicker(__didselect_)-5neeo~13e421.md) — Called after contacts have been selected by the user.
- [`contactPicker(_:didSelectContactProperties:)`](contactpicker(__didselectcontactproperties_)~78ea3b.md) — Called after contact properties have been selected by the user.
