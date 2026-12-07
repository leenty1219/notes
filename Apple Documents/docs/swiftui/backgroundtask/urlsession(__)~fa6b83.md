---
title: "urlSession(_:)"
path: /documentation/swiftui/backgroundtask/urlsession(_:)
url: https://developer.apple.com/documentation/swiftui/backgroundtask/urlsession(_:)
kind: method
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# urlSession(_:)

*Type Method*

A task that responds to background URL sessions matching the given identifier.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func urlSession(_ identifier: String) -> BackgroundTask<Void, Void>
```

## Parameters

- `identifier`: The identifier to match.

## Return Value

A background task that you can handle with your app or extension.

## See Also

### Responding to URL sessions

- [`urlSession`](urlsession.md) — A task that responds to background URL sessions.
- [`urlSession(matching:)`](urlsession(matching_)~f06705.md) — A task that responds to background URL sessions matching the given predicate.
