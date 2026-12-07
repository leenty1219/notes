---
title: "getStateOfContentBlocker(withIdentifier:completionHandler:)"
path: /documentation/safariservices/sfcontentblockermanager/getstateofcontentblocker(withidentifier:completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfcontentblockermanager/getstateofcontentblocker(withidentifier:completionhandler:)
kind: method
module: Safari Services
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, visionOS 1.0+"
---

# getStateOfContentBlocker(withIdentifier:completionHandler:)

*Type Method*

Determines the state of your content blocker.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, visionOS 1.0+

```swift
class func getStateOfContentBlocker(withIdentifier identifier: String, completionHandler: @escaping @Sendable (SFContentBlockerState?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
class func stateOfContentBlocker(withIdentifier identifier: String) async throws -> SFContentBlockerState
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `identifier`: The bundle identifier of your content blocker extension.
- `completionHandler`: The code block to invoke with the state of the content blocker.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> class func stateOfContentBlocker(withIdentifier identifier: String) async throws -> SFContentBlockerState
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

The `state` parameter of the completion handler’s `SFContentBlockerState` contains the [`isEnabled`](../sfcontentblockerstate/isenabled.md) property. If the content blocker is enabled, `state.isEnabled` is [`true`](../../swift/true.md); otherwise it’s [`false`](../../swift/false.md). See [`SFContentBlockerState`](../sfcontentblockerstate.md).
