---
title: "strokeBorder(lineWidth:)"
path: /documentation/charts/basicchartsymbolshape/strokeborder(linewidth:)
url: https://developer.apple.com/documentation/charts/basicchartsymbolshape/strokeborder(linewidth:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# strokeBorder(lineWidth:)

*Instance Method*

Creates a stroked symbol shape by inner-stroking the basic symbol shape.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func strokeBorder(lineWidth: CGFloat = 1) -> some ChartSymbolShape

```

## Parameters

- `lineWidth`: The stroke line width.

## Return Value

A symbol shape that strokes the shape of `self`.
