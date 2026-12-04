---
title: "init(_:)"
path: /documentation/regexbuilder/local/init(_:)-190tm
url: https://developer.apple.com/documentation/regexbuilder/local/init(_:)-190tm
kind: init
module: RegexBuilder
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(_:)

*Initializer*

Creates an atomic group with the given regex component.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init(_ component: some RegexComponent) where Output == Substring
```

## Parameters

- `component`: The regex component to wrap in an atomic group.
