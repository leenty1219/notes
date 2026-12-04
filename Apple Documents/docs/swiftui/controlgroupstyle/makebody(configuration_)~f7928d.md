---
title: "makeBody(configuration:)"
path: /documentation/swiftui/controlgroupstyle/makebody(configuration:)
url: https://developer.apple.com/documentation/swiftui/controlgroupstyle/makebody(configuration:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+, visionOS 1.0+"
---

# makeBody(configuration:)

*Instance Method*

Creates a view representing the body of a control group.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+, visionOS 1.0+

```swift
@ContentBuilder @MainActor @preconcurrency func makeBody(configuration: Self.Configuration) -> Self.Body
```

## Parameters

- `configuration`: The properties of the control group instance being created.

## Discussion

This method will be called for each instance of [`ControlGroup`](../controlgroup.md) created within a view hierarchy where this style is the current `ControlGroupStyle`.

## See Also

### Creating custom control group styles

- [`ControlGroupStyle.Configuration`](configuration.md) — The properties of a `ControlGroup` instance being created.
- [`Body`](body.md) — A view representing the body of a control group.
