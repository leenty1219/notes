---
title: "foregroundStyle(_:)"
path: /documentation/charts/axismark/foregroundstyle(_:)
url: https://developer.apple.com/documentation/charts/axismark/foregroundstyle(_:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# foregroundStyle(_:)

*Instance Method*

Sets the axis content’s foreground elements to use a given style.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func foregroundStyle<S>(_ style: S) -> some AxisMark where S : ShapeStyle

```

## Parameters

- `style`: The color or pattern to use when filling in the foreground elements.

## Return Value

An axis content that uses the given foreground style.
