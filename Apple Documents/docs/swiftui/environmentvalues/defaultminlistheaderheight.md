---
title: "defaultMinListHeaderHeight"
path: /documentation/swiftui/environmentvalues/defaultminlistheaderheight
url: https://developer.apple.com/documentation/swiftui/environmentvalues/defaultminlistheaderheight
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# defaultMinListHeaderHeight

*Instance Property*

The default minimum height of a header in a list.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var defaultMinListHeaderHeight: CGFloat? { get set }
```

## Discussion

When this value is `nil`, the system chooses the appropriate height. The default is `nil`.

## See Also

### Configuring a list’s layout

- [`listRowInsets(_:)`](../view/listrowinsets(__)~1e5245.md) — Applies an inset to the rows in a list.
- [`listRowInsets(_:_:)`](../view/listrowinsets(____)~e363a0.md) — Sets the insets of rows in a list on the specified edges.
- [`defaultMinListRowHeight`](defaultminlistrowheight.md) — The default minimum height of rows in a list.
- [`listRowSpacing(_:)`](../view/listrowspacing(__)~2ce2bc.md) — Sets the vertical spacing between two adjacent rows in a List.
- [`listSectionSpacing(_:)`](../view/listsectionspacing(__)~506bdd.md) — Sets the spacing between adjacent sections in a [`List`](../list.md) to a custom value.
- [`ListSectionSpacing`](../listsectionspacing.md) — The spacing options between two adjacent sections in a list.
- [`listSectionMargins(_:_:)`](../view/listsectionmargins(____)~e513c0.md) — Set the section margins for the specific edges.
