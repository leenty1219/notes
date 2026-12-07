---
title: "init(_:)"
path: /documentation/regexbuilder/capture/init(_:)-6w2zh
url: https://developer.apple.com/documentation/regexbuilder/capture/init(_:)-6w2zh
kind: init
module: RegexBuilder
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(_:)

*Initializer*

Creates a capture for the given component.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init<W, C1, C2, C3>(@RegexComponentBuilder _ componentBuilder: () -> some RegexComponent) where Output == (Substring, W, C1, C2, C3)
```

## Parameters

- `componentBuilder`: A builder closure that generates a regex component to capture.
