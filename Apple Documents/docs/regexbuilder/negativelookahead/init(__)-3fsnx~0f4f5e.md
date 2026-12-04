---
title: "init(_:)"
path: /documentation/regexbuilder/negativelookahead/init(_:)-3fsnx
url: https://developer.apple.com/documentation/regexbuilder/negativelookahead/init(_:)-3fsnx
kind: init
module: RegexBuilder
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(_:)

*Initializer*

Creates a negative lookahead from the given regex component.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init<R>(_ component: R) where Output == R.RegexOutput, R : RegexComponent
```
