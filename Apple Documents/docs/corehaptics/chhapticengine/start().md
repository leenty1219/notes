---
title: "start()"
path: /documentation/corehaptics/chhapticengine/start()
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/start()
kind: method
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# start()

*Instance Method*

Synchronously starts the haptic engine.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
func start() throws
```

## Mentioned in

- [Playing a single-tap haptic pattern](../playing-a-single-tap-haptic-pattern.md)
- [Preparing your app to play haptics](../preparing-your-app-to-play-haptics.md)

## Discussion

This method blocks all subsequent event processing on the current thread until the engine has started. It throws an error if the engine can’t start.

## See Also

### Starting and Stopping the Haptic Engine

- [`start(completionHandler:)`](start(completionhandler_)~6ce497.md) — Asynchronously starts the haptic engine.
- [`stop(completionHandler:)`](stop(completionhandler_)~d5091a.md) — Asynchronously stops the haptic engine and executes the completion handler once the engine has stopped.
- [`CHHapticEngine.CompletionHandler`](completionhandler.md) — A typealias for a completion handler that the engine calls after starting or stopping.
