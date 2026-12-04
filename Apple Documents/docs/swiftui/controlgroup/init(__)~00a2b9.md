---
title: "init(_:)"
path: /documentation/swiftui/controlgroup/init(_:)
url: https://developer.apple.com/documentation/swiftui/controlgroup/init(_:)
kind: init
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+, visionOS 1.0+"
---

# init(_:)

*Initializer*

Creates a control group based on a style configuration.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+, visionOS 1.0+

```swift
nonisolated init(_ configuration: ControlGroupStyleConfiguration)
```

## Discussion

Use this initializer within the [`makeBody(configuration:)`](../controlgroupstyle/makebody(configuration_)~f7928d.md) method of a [`ControlGroupStyle`](../controlgroupstyle.md) instance to create an instance of the control group being styled. This is useful for custom control group styles that modify the current control group style.

For example, the following code creates a new, custom style that places a red border around the current control group:

```swift
struct RedBorderControlGroupStyle: ControlGroupStyle {
    func makeBody(configuration: Configuration) -> some View {
        ControlGroup(configuration)
            .border(Color.red)
    }
}
```
