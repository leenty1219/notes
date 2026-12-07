---
title: "urlSession"
path: /documentation/swiftui/backgroundtask/urlsession
url: https://developer.apple.com/documentation/swiftui/backgroundtask/urlsession
kind: property
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# urlSession

*Type Property*

A task that responds to background URL sessions.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static var urlSession: BackgroundTask<String, Void> { get }
```

## See Also

### Responding to URL sessions

- [`urlSession(_:)`](urlsession(__)~fa6b83.md) — A task that responds to background URL sessions matching the given identifier.
- [`urlSession(matching:)`](urlsession(matching_)~f06705.md) — A task that responds to background URL sessions matching the given predicate.
