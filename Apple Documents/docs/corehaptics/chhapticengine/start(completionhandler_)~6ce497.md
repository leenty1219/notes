---
title: "start(completionHandler:)"
path: /documentation/corehaptics/chhapticengine/start(completionhandler:)
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/start(completionhandler:)
kind: method
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# start(completionHandler:)

*Instance Method*

Asynchronously starts the haptic engine.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
func start(completionHandler: (@Sendable ((any Error)?) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
func start() async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `completionHandler`: The closure the system calls to indicate whether the server started successfully or encountered an error.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func start() async throws
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Starting and Stopping the Haptic Engine

- [`start()`](start().md) — Synchronously starts the haptic engine.
- [`stop(completionHandler:)`](stop(completionhandler_)~d5091a.md) — Asynchronously stops the haptic engine and executes the completion handler once the engine has stopped.
- [`CHHapticEngine.CompletionHandler`](completionhandler.md) — A typealias for a completion handler that the engine calls after starting or stopping.
