---
title: "widgetFamily"
path: /documentation/swiftui/environmentvalues/widgetfamily
url: https://developer.apple.com/documentation/swiftui/environmentvalues/widgetfamily
kind: property
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 26.0+, watchOS 9.0+"
---

# widgetFamily

*Instance Property*

The template of the widget — small, medium, or large.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 26.0+, watchOS 9.0+

```swift
var widgetFamily: WidgetFamily { get }
```

## Discussion

Use this value to retrieve the widget size that the user chose for a widget.

## See Also

### Widgets

- [`showsWidgetContainerBackground`](showswidgetcontainerbackground.md) — An environment variable that indicates whether the background of a widget appears.
- [`showsWidgetLabel`](showswidgetlabel.md) — A Boolean value that indicates whether an accessory family widget can display an accessory label.
- [`widgetRenderingMode`](widgetrenderingmode.md) — The widget’s rendering mode, based on where the system is displaying it.
- [`widgetContentMargins`](widgetcontentmargins.md) — A property that identifies the content margins of a widget.
