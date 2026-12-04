---
title: "CHHapticEngine.CompletionHandler"
path: /documentation/corehaptics/chhapticengine/completionhandler
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/completionhandler
kind: typealias
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticEngine.CompletionHandler

*Type Alias*

A typealias for a completion handler that the engine calls after starting or stopping.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+

```swift
typealias CompletionHandler = ((any Error)?) -> Void
```

## See Also

### Starting and Stopping the Haptic Engine

- [`start()`](start().md) — Synchronously starts the haptic engine.
- [`start(completionHandler:)`](start(completionhandler_)~6ce497.md) — Asynchronously starts the haptic engine.
- [`stop(completionHandler:)`](stop(completionhandler_)~d5091a.md) — Asynchronously stops the haptic engine and executes the completion handler once the engine has stopped.
