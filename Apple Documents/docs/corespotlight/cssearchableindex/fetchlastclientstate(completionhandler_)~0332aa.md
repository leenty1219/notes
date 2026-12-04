---
title: "fetchLastClientState(completionHandler:)"
path: /documentation/corespotlight/cssearchableindex/fetchlastclientstate(completionhandler:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableindex/fetchlastclientstate(completionhandler:)
kind: method
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# fetchLastClientState(completionHandler:)

*Instance Method*

Fetches the app’s most recent client state information asynchronously.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
func fetchLastClientState(completionHandler: @escaping @Sendable (Data?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func fetchLastClientState() async throws -> Data
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `completionHandler`: The block to call when the request has been *journaled* by the index, which means that the index makes a note that it has to perform this operation. Note that the request may not have completed.

  The block receives the following parameter:

  - **error**: If an error occurred, this parameter holds an error object that explains the error. Otherwise, the value of this parameter is `nil`.

## Mentioned in

- [Adding your app’s content to Spotlight indexes](../adding-your-app-s-content-to-spotlight-indexes.md)

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func fetchLastClientState() async throws -> Data
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

## See Also

### Batching index updates

- [`beginBatch()`](beginbatch().md) — Begins a batch of updates to an index.
- [`endBatch(withClientState:completionHandler:)`](endbatch(withclientstate_completionhandler_)~5e5585.md) — Ends a batch of index updates and stores the specified state information.
- [`endIndexBatch(expectedClientState:newClientState:completionHandler:)`](endindexbatch(expectedclientstate_newclientstate_completionhandler_)~8c15d2.md) — Ends a batch of index updates and stores the specified state information.
