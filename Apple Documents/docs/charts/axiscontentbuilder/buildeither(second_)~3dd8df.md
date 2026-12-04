---
title: "buildEither(second:)"
path: /documentation/charts/axiscontentbuilder/buildeither(second:)
url: https://developer.apple.com/documentation/charts/axiscontentbuilder/buildeither(second:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# buildEither(second:)

*Type Method*

Provides support for “if-else” statements in multi-statement closures, producing conditional content for the “else” branch.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func buildEither<T1, T2>(second: T2) -> BuilderConditional<T1, T2> where T1 : AxisContent, T2 : AxisContent
```
