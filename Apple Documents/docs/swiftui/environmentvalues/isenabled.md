---
title: "isEnabled"
path: /documentation/swiftui/environmentvalues/isenabled
url: https://developer.apple.com/documentation/swiftui/environmentvalues/isenabled
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# isEnabled

*Instance Property*

A Boolean value that indicates whether the view associated with this environment allows user interaction.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var isEnabled: Bool { get set }
```

## Discussion

The default value is `true`.

## See Also

### Managing view interaction

- [`disabled(_:)`](../view/disabled(__)~7b95a6.md) — Adds a condition that controls whether someone can interact with this view.
- [`interactionActivityTrackingTag(_:)`](../view/interactionactivitytrackingtag(__)~b4b045.md) — Sets a tag that you use for tracking interactivity.
- [`invalidatableContent(_:)`](../view/invalidatablecontent(__)~84a270.md) — Mark the receiver as their content might be invalidated.
