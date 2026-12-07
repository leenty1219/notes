---
title: "makeBody(configuration:)"
path: /documentation/swiftui/defaultbuttonstyle/makebody(configuration:)
url: https://developer.apple.com/documentation/swiftui/defaultbuttonstyle/makebody(configuration:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# makeBody(configuration:)

*Instance Method*

Creates a view that represents the body of a button.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
nonisolated func makeBody(configuration: DefaultButtonStyle.Configuration) -> some View

```

## Parameters

- `configuration`: The properties of the button.

## Discussion

The system calls this method for each [`Button`](../button.md) instance in a view hierarchy where this style is the current button style.
