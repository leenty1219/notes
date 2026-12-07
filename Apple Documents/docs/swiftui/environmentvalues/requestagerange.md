---
title: "requestAgeRange"
path: /documentation/swiftui/environmentvalues/requestagerange
url: https://developer.apple.com/documentation/swiftui/environmentvalues/requestagerange
kind: property
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+"
---

# requestAgeRange

*Instance Property*

An action that presents a system interface to request a person’s age range.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+

```swift
var requestAgeRange: DeclaredAgeRangeAction { get }
```

## Discussion

Call this action from a [`Button`](../button.md) or [`onAppear(perform:)`](../view/onappear(perform_)~89f0c9.md) to ask people to share their age range with your app.
