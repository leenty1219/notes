---
title: "CNContactPicker"
path: /documentation/contactsui/cncontactpicker
url: https://developer.apple.com/documentation/contactsui/cncontactpicker
kind: class
module: Contacts UI
platforms: "macOS 10.11+"
---

# CNContactPicker

*Class*

A popover-based interface for selecting a contact.

**Availability:** macOS 10.11+

```swift
class CNContactPicker
```

## Overview

Before displaying the popover, configure the [`displayedKeys`](cncontactpicker/displayedkeys.md) property with the information you want to display in the interface.

## Topics

### Responding to Picker Interactions

- [`delegate`](cncontactpicker/delegate.md) — The picker delegate to be notified when the user chooses a contact.
- [`CNContactPickerDelegate`](cncontactpickerdelegate.md) — The methods that you implement to respond to contact-picker user events.

### Configuring the Picker Contents

- [`displayedKeys`](cncontactpicker/displayedkeys.md) — The keys to be displayed when a contact is expanded.

### Displaying the Popover

- [`showRelative(to:of:preferredEdge:)`](cncontactpicker/showrelative(to_of_preferrededge_)~780cb0.md) — Shows the picker popover anchored to the specified view.

### Closing the Popover

- [`close()`](cncontactpicker/close().md) — Closes the popover.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Contact pickers

- [`CNContactPickerViewController`](cncontactpickerviewcontroller.md) — A view controller that displays an interface for picking contacts.
