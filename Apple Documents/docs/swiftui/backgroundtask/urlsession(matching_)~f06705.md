---
title: "urlSession(matching:)"
path: /documentation/swiftui/backgroundtask/urlsession(matching:)
url: https://developer.apple.com/documentation/swiftui/backgroundtask/urlsession(matching:)
kind: method
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# urlSession(matching:)

*Type Method*

A task that responds to background URL sessions matching the given predicate.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func urlSession(matching: @escaping @Sendable (String) -> Bool) -> BackgroundTask<String, Void>
```

## Parameters

- `matching`: The predicate to match.

## Return Value

A background task that you can handle with your app or extension.

## See Also

### Responding to URL sessions

- [`urlSession`](urlsession.md) — A task that responds to background URL sessions.
- [`urlSession(_:)`](urlsession(__)~fa6b83.md) — A task that responds to background URL sessions matching the given identifier.
