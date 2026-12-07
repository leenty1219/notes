---
title: "SFSafariExtensionViewController"
path: /documentation/safariservices/sfsafariextensionviewcontroller
url: https://developer.apple.com/documentation/safariservices/sfsafariextensionviewcontroller
kind: class
module: Safari Services
platforms: "macOS 10.12+"
---

# SFSafariExtensionViewController

*Class*

The view controller for a popover associated with your app extension.

**Availability:** macOS 10.12+

```swift
class SFSafariExtensionViewController
```

## Mentioned in

- [Adjusting settings for a toolbar item](adjusting-settings-for-a-toolbar-item.md)

## Overview

If your toolbar item has a popover, your popover view controller should be a subclass of this class. As with other macOS development, typically you want to add your own outlets and actions to the view controller, and provide an XIB file for its user interface.

Your view controller’s contents must use Auto Layout.

## Topics

### Instance Methods

- [`dismissPopover()`](sfsafariextensionviewcontroller/dismisspopover().md)

## Relationships

### Inherits From

- [`NSViewController`](../appkit/nsviewcontroller.md) — A controller that manages a view, typically loaded from a nib file.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSEditor`](../appkit/nseditor.md)
- [`NSExtensionRequestHandling`](../foundation/nsextensionrequesthandling.md) — The interface an app extension uses to respond to a request from a host app.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSeguePerforming`](../appkit/nssegueperforming.md) — A set of methods that support the mediation of a custom segue.
- [`NSStandardKeyBindingResponding`](../appkit/nsstandardkeybindingresponding.md) — Methods that responder subclasses implement to support key binding commands, such as inserting tabs and newlines, or moving the insertion point.
- [`NSTouchBarProvider`](../appkit/nstouchbarprovider.md) — A protocol that an object adopts to create a bar object in your app.
- [`NSUserActivityRestoring`](../appkit/nsuseractivityrestoring.md) — A protocol that marks classes to restore the state of your app to continue a user activity.
- [`NSUserInterfaceItemIdentification`](../appkit/nsuserinterfaceitemidentification.md) — A set of methods used to associate a unique identifier with objects in your user interface.

## See Also

### Contextual menu and toolbar items

- [Using contextual menu and toolbar item keys](using-contextual-menu-and-toolbar-item-keys.md) — Learn about adding contextual menu items and toolbar items to a Safari app extension with information property list keys.
- [Adjusting settings for a toolbar item](adjusting-settings-for-a-toolbar-item.md) — Customize a toolbar item for your Safari app extension.
- [Adjusting settings for contextual menu items](adjusting-settings-for-contextual-menu-items.md) — Customize contextual menu items for your Safari app extension.
- [`SFSafariToolbarItem`](sfsafaritoolbaritem.md) — A proxy for a Safari app extension toolbar item in a Safari window.
