---
title: "AVLegibleMediaOptionsMenuController.MenuContents"
path: /documentation/avkit/avlegiblemediaoptionsmenucontroller/menucontents
url: https://developer.apple.com/documentation/avkit/avlegiblemediaoptionsmenucontroller/menucontents
kind: struct
module: AVKit
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+"
---

# AVLegibleMediaOptionsMenuController.MenuContents

*Structure*

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+

```swift
struct MenuContents
```

## Overview

```
		An option set, describing the different contents of legible option menus.
```

```
		Describes the legible contents of a legible options menu
```

```
		Describes the caption appearance contents of a legible options menu.
```

```
		Describes all the contents of a legible options menu.
```

## Topics

### Creating menu contents

- [`init(rawValue:)`](menucontents/init(rawvalue_)~856649.md)

### Menu content options

- [`all`](menucontents/all.md)
- [`captionAppearance`](menucontents/captionappearance.md)
- [`legible`](menucontents/legible.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Managing the menu

- [`menu(contents:)`](menu(contents_)~024e36.md)
- [`menuState`](menustate.md)
- [`AVLegibleMediaOptionsMenuState`](../avlegiblemediaoptionsmenustate.md)
- [`AVLegibleMediaOptionsMenuController.StateChangeReason`](statechangereason.md)
