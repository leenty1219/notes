---
title: "appRefresh(_:)"
path: /documentation/swiftui/backgroundtask/apprefresh(_:)
url: https://developer.apple.com/documentation/swiftui/backgroundtask/apprefresh(_:)
kind: method
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# appRefresh(_:)

*Type Method*

A task that updates your app’s state in the background for a matching identifier.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func appRefresh(_ identifier: String) -> BackgroundTask<Void, Void>
```

## Parameters

- `identifier`: The identifier to match.

## Return Value

A background task that you can handle with your app or extension.

## See Also

### Refreshing the app

- [`appRefresh`](apprefresh.md) — A task that updates your app’s state in the background. *(deprecated)*
