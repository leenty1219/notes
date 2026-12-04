---
title: "init()"
path: /documentation/swiftui/app/init()
url: https://developer.apple.com/documentation/swiftui/app/init()
kind: init
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# init()

*Initializer*

Creates an instance of the app using the body that you define for its content.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
@MainActor @preconcurrency init()
```

## Discussion

Swift synthesizes a default initializer for structures that don’t provide one. You typically rely on the default initializer for your app.

## See Also

### Running an app

- [`main()`](main().md) — Initializes and runs the app.
