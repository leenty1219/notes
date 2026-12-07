---
title: "init(_:rounded:)"
path: /documentation/corevideo/cvimagesize/init(_:rounded:)
url: https://developer.apple.com/documentation/corevideo/cvimagesize/init(_:rounded:)
kind: init
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(_:rounded:)

*Initializer*

Convert `CGSize` to [`CVImageSize`](../cvimagesize.md) using the given rounding rule.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(_ size: CGSize, rounded rule: FloatingPointRoundingRule = .down)
```

## Discussion

The same rounding rule is applied to both height and width.
