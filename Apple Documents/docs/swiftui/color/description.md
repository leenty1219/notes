---
title: "description"
path: /documentation/swiftui/color/description
url: https://developer.apple.com/documentation/swiftui/color/description
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# description

*Instance Property*

A textual representation of the color.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var description: String { get }
```

## Discussion

Use this method to get a string that represents the color. The [`print(_:separator:terminator:)`](../../swift/print(__separator_terminator_)~9d19d9.md) function uses this property to get a string representing an instance:

```swift
print(Color.red)
// Prints "red"
```
