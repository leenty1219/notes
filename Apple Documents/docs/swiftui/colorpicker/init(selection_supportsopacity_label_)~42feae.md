---
title: "init(selection:supportsOpacity:label:)"
path: /documentation/swiftui/colorpicker/init(selection:supportsopacity:label:)
url: https://developer.apple.com/documentation/swiftui/colorpicker/init(selection:supportsopacity:label:)
kind: init
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# init(selection:supportsOpacity:label:)

*Initializer*

Creates an instance that selects a color.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
nonisolated init(selection: Binding<CGColor>, supportsOpacity: Bool = true, @ContentBuilder label: () -> Label)
```

## Parameters

- `selection`: A [`Binding`](../binding.md) to the variable that displays the selected `CGColor`.
- `supportsOpacity`: A Boolean value that indicates whether the color picker allows adjusting the selected color’s opacity; the default is `true`.
- `label`: A view that describes the use of the selected color. The system color picker UI sets it’s title using the text from this view.

## See Also

### Creating a color picker

- [`init(_:selection:supportsOpacity:)`](init(__selection_supportsopacity_)~dc8506.md) — Creates a color picker with a text label generated from a title string resource.
