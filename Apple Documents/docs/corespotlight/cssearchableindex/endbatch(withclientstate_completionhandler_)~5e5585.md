---
title: "endBatch(withClientState:completionHandler:)"
path: /documentation/corespotlight/cssearchableindex/endbatch(withclientstate:completionhandler:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableindex/endbatch(withclientstate:completionhandler:)
kind: method
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# endBatch(withClientState:completionHandler:)

*Instance Method*

Ends a batch of index updates and stores the specified state information.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
func endBatch(withClientState clientState: Data, completionHandler: (@Sendable ((any Error)?) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func endBatch(withClientState clientState: Data) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `clientState`: Up to 250 bytes of information that can help you recover from a crash and resume indexing.
- `completionHandler`: The block that’s called after the client state has been stored.

  The block receives the following parameter:

  - **error**: If an error occurred, this parameter holds an error object that explains the error. Otherwise, the value of this parameter is `nil`.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func endBatch(withClientState clientState: Data) async throws
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Batching index updates

- [`beginBatch()`](beginbatch().md) — Begins a batch of updates to an index.
- [`endIndexBatch(expectedClientState:newClientState:completionHandler:)`](endindexbatch(expectedclientstate_newclientstate_completionhandler_)~8c15d2.md) — Ends a batch of index updates and stores the specified state information.
- [`fetchLastClientState(completionHandler:)`](fetchlastclientstate(completionhandler_)~0332aa.md) — Fetches the app’s most recent client state information asynchronously.
