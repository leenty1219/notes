---
title: "AVLegibleMediaOptionsMenuController"
path: /documentation/avkit/avlegiblemediaoptionsmenucontroller
url: https://developer.apple.com/documentation/avkit/avlegiblemediaoptionsmenucontroller
kind: class
module: AVKit
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+"
---

# AVLegibleMediaOptionsMenuController

*Class*

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+

```swift
class AVLegibleMediaOptionsMenuController
```

## Overview

A menu controller for legible media options (subtitles/captions)

Supports both media track selection and caption appearance customization. When initialized without a player, only caption appearance options are available. When initialized with a player, both media tracks and caption appearance are available.

## Topics

### Creating a menu controller

- [`init(player:)`](avlegiblemediaoptionsmenucontroller/init(player_)~8409ce.md)

### Managing the menu

- [`menu(contents:)`](avlegiblemediaoptionsmenucontroller/menu(contents_)~024e36.md)
- [`menuState`](avlegiblemediaoptionsmenucontroller/menustate.md)
- [`AVLegibleMediaOptionsMenuController.MenuContents`](avlegiblemediaoptionsmenucontroller/menucontents.md)
- [`AVLegibleMediaOptionsMenuState`](avlegiblemediaoptionsmenustate.md)
- [`AVLegibleMediaOptionsMenuController.StateChangeReason`](avlegiblemediaoptionsmenucontroller/statechangereason.md)

### Accessing the player

- [`player`](avlegiblemediaoptionsmenucontroller/player.md)

### Configuring a delegate

- [`delegate`](avlegiblemediaoptionsmenucontroller/delegate-swift.property.md)
- [`AVLegibleMediaOptionsMenuController.Delegate`](avlegiblemediaoptionsmenucontroller/delegate-swift.protocol.md)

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

### Media and content selection

- [`AVLegibleMediaOptionsMenuState`](avlegiblemediaoptionsmenustate.md)
- [`AVContentSelectionViewController`](avcontentselectionviewcontroller.md) — A view controller for providing additional UI to the multiview experience.
