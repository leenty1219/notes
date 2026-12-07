---
title: "labelsVisibility"
path: /documentation/swiftui/environmentvalues/labelsvisibility
url: https://developer.apple.com/documentation/swiftui/environmentvalues/labelsvisibility
kind: property
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# labelsVisibility

*Instance Property*

The labels visibility set by [`labelsVisibility(_:)`](../view/labelsvisibility(__)~e4fb4c.md).

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var labelsVisibility: Visibility { get set }
```

## Discussion

Read this environment value from within a view to obtain the preferred visibility for labels within the hierarchy. If you would like to dynamically hide the label of your custom view, make sure to include an accessibility label via the [`accessibilityLabel(content:)`](../view/accessibilitylabel(content_)~03d48b.md) modifier as illustrated below:

```swift
@Environment(\.labelsVisibility)
private var labelsVisibility

var body: some View {
    VStack {
        QuizCardView()
        if labelsVisibility != .hidden {
            label
        }
    }
    .accessibilityLabel {
        label
    }
}

private var label: some View {
    Text("Quiz Card")
}
```

## See Also

### Hiding system elements

- [`labelsHidden()`](../view/labelshidden().md) — Hides the labels of any controls contained within this view.
- [`labelsVisibility(_:)`](../view/labelsvisibility(__)~e4fb4c.md) — Controls the visibility of labels of any controls contained within this view.
- [`menuIndicator(_:)`](../view/menuindicator(__)~316b99.md) — Sets the menu indicator visibility for controls within this view.
- [`persistentSystemOverlays(_:)`](../view/persistentsystemoverlays(__)~8dc02c.md) — Sets the preferred visibility of the non-transient system views overlaying the app.
- [`Visibility`](../visibility.md) — The visibility of a UI element, chosen automatically based on the platform, current context, and other factors.
- [`statusBarHidden(_:)`](../view/statusbarhidden(__)~95e63f.md) — Sets the visibility of the status bar. *(deprecated)*
