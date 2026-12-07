---
title: "DefaultPickerStyle"
path: /documentation/swiftui/defaultpickerstyle
url: https://developer.apple.com/documentation/swiftui/defaultpickerstyle
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# DefaultPickerStyle

*Structure*

The default picker style, based on the picker’s context.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct DefaultPickerStyle
```

## Overview

You can also use [`automatic`](pickerstyle/automatic.md) to construct this style.

## Topics

### Creating the picker style

- [`init()`](defaultpickerstyle/init().md) — Creates a default picker style.

## Relationships

### Conforms To

- [`PickerStyle`](pickerstyle.md) — A type that specifies the appearance and interaction of all pickers within a view hierarchy.

## See Also

### Supporting types

- [`InlinePickerStyle`](inlinepickerstyle.md) — A `PickerStyle` where each option is displayed inline with other views in the current container.
- [`MenuPickerStyle`](menupickerstyle.md) — A picker style that presents the options as a menu when the user presses a button, or as a submenu when nested within a larger menu.
- [`NavigationLinkPickerStyle`](navigationlinkpickerstyle.md) — A picker style represented by a navigation link that presents the options by pushing a List-style picker view.
- [`PalettePickerStyle`](palettepickerstyle.md) — A picker style that presents the options as a row of compact elements.
- [`RadioGroupPickerStyle`](radiogrouppickerstyle.md) — A picker style that presents the options as a group of radio buttons.
- [`SegmentedPickerStyle`](segmentedpickerstyle.md) — A picker style that presents the options in a segmented control.
- [`TabsPickerStyle`](tabspickerstyle.md) — A picker style that presents options as segmented tabs.
- [`WheelPickerStyle`](wheelpickerstyle.md) — A picker style that presents the options in a scrollable wheel that shows the selected option and a few neighboring options.
- [`PopUpButtonPickerStyle`](popupbuttonpickerstyle.md) — A picker style that presents the options as a menu when the user presses a button. *(deprecated)*
