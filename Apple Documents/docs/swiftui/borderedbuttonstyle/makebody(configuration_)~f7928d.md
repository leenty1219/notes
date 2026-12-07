---
title: "makeBody(configuration:)"
path: /documentation/swiftui/borderedbuttonstyle/makebody(configuration:)
url: https://developer.apple.com/documentation/swiftui/borderedbuttonstyle/makebody(configuration:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# makeBody(configuration:)

*Instance Method*

Creates a view that represents the body of a button.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
nonisolated func makeBody(configuration: BorderedButtonStyle.Configuration) -> some View

```

## Parameters

- `configuration`: The properties of the button.

## Discussion

The system calls this method for each [`Button`](../button.md) instance in a view hierarchy where this style is the current button style.
