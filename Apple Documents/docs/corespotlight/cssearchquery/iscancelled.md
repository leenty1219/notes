---
title: "isCancelled"
path: /documentation/corespotlight/cssearchquery/iscancelled
url: https://developer.apple.com/documentation/corespotlight/cssearchquery/iscancelled
kind: property
module: Core Spotlight
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, visionOS 1.0+"
---

# isCancelled

*Instance Property*

A Boolean value that indicates whether the current query is no longer running.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, visionOS 1.0+

```swift
var isCancelled: Bool { get }
```

## Discussion

The value of this property is `true` if you canceled it, and `false` if it’s still running or able to run.

## See Also

### Executing the query with handler blocks

- [`start()`](start().md) — Starts searching the index for items that match the current query string and parameters.
- [`cancel()`](cancel().md) — Cancels the current query operation.
- [`foundItemCount`](founditemcount.md) — The number of matching items found for the given query string.
- [`foundItemsHandler`](founditemshandler.md) — The block to execute when the query delivers a new batch of matching items.
- [`completionHandler`](completionhandler.md) — The block to execute when the query finishes delivering all results.
