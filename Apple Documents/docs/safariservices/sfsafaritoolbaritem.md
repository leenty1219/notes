---
title: "SFSafariToolbarItem"
path: /documentation/safariservices/sfsafaritoolbaritem
url: https://developer.apple.com/documentation/safariservices/sfsafaritoolbaritem
kind: class
module: Safari Services
platforms: "macOS 10.12+"
---

# SFSafariToolbarItem

*Class*

A proxy for a Safari app extension toolbar item in a Safari window.

**Availability:** macOS 10.12+

```swift
class SFSafariToolbarItem
```

## Overview

Your app extension only uses this object when it wants to explicitly set the toolbar item state. Typically, other state changes occur automatically. Safari calls [`validateToolbarItem(in:validationHandler:)`](sfsafariextensionhandling/validatetoolbaritem(in_validationhandler_)~87b2a0.md) on your app extension handler when changes, such as navigation to a webpage, could affect the state of the toolbar item.

## Topics

### Controlling Toolbar Items

- [`setEnabled(_:withBadgeText:)`](sfsafaritoolbaritem/setenabled(__withbadgetext_)~c5d224.md) — Sets the enabled state and the badge text for the toolbar item. *(deprecated)*
- [`setBadgeText(_:)`](sfsafaritoolbaritem/setbadgetext(__)~a209c2.md) — Sets the badge text for the toolbar item.
- [`setEnabled(_:)`](sfsafaritoolbaritem/setenabled(__)~75fa43.md) — Sets whether the toolbar item is enabled.
- [`setImage(_:)`](sfsafaritoolbaritem/setimage(__)~2918c0.md) — Sets the image displayed in the toolbar button.
- [`setLabel(_:)`](sfsafaritoolbaritem/setlabel(__)~3a52a4.md)

### Instance Methods

- [`showPopover()`](sfsafaritoolbaritem/showpopover().md)

### Initializers

- [`init(coder:)`](sfsafaritoolbaritem/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Contextual menu and toolbar items

- [Using contextual menu and toolbar item keys](using-contextual-menu-and-toolbar-item-keys.md) — Learn about adding contextual menu items and toolbar items to a Safari app extension with information property list keys.
- [Adjusting settings for a toolbar item](adjusting-settings-for-a-toolbar-item.md) — Customize a toolbar item for your Safari app extension.
- [Adjusting settings for contextual menu items](adjusting-settings-for-contextual-menu-items.md) — Customize contextual menu items for your Safari app extension.
- [`SFSafariExtensionViewController`](sfsafariextensionviewcontroller.md) — The view controller for a popover associated with your app extension.
