---
title: "endIndexBatch(expectedClientState:newClientState:completionHandler:)"
path: /documentation/corespotlight/cssearchableindex/endindexbatch(expectedclientstate:newclientstate:completionhandler:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableindex/endindexbatch(expectedclientstate:newclientstate:completionhandler:)
kind: method
module: Core Spotlight
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# endIndexBatch(expectedClientState:newClientState:completionHandler:)

*Instance Method*

Ends a batch of index updates and stores the specified state information.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
func endIndexBatch(expectedClientState: Data?, newClientState: Data, completionHandler: (@Sendable ((any Error)?) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func endIndexBatch(expectedClientState: Data?, newClientState: Data) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `expectedClientState`: The client state data from the previous batch.
- `newClientState`: Up to 250 bytes of app-specific data that can help you recover from a crash and resume indexing.
- `completionHandler`: The block to call with the results. The block receives the following parameter:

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
- [`endBatch(withClientState:completionHandler:)`](endbatch(withclientstate_completionhandler_)~5e5585.md) — Ends a batch of index updates and stores the specified state information.
- [`fetchLastClientState(completionHandler:)`](fetchlastclientstate(completionhandler_)~0332aa.md) — Fetches the app’s most recent client state information asynchronously.
