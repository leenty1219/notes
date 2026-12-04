---
title: "beginBatch()"
path: /documentation/corespotlight/cssearchableindex/beginbatch()
url: https://developer.apple.com/documentation/corespotlight/cssearchableindex/beginbatch()
kind: method
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# beginBatch()

*Instance Method*

Begins a batch of updates to an index.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
func beginBatch()
```

## Discussion

Don’t call this method again before [`endBatch(withClientState:completionHandler:)`](endbatch(withclientstate_completionhandler_)~5e5585.md) has returned. (You can call it again before the completion handler passed to [`endBatch(withClientState:completionHandler:)`](endbatch(withclientstate_completionhandler_)~5e5585.md) has been called.)

## See Also

### Batching index updates

- [`endBatch(withClientState:completionHandler:)`](endbatch(withclientstate_completionhandler_)~5e5585.md) — Ends a batch of index updates and stores the specified state information.
- [`endIndexBatch(expectedClientState:newClientState:completionHandler:)`](endindexbatch(expectedclientstate_newclientstate_completionhandler_)~8c15d2.md) — Ends a batch of index updates and stores the specified state information.
- [`fetchLastClientState(completionHandler:)`](fetchlastclientstate(completionhandler_)~0332aa.md) — Fetches the app’s most recent client state information asynchronously.
