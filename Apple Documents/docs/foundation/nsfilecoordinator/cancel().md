---
title: "cancel()"
path: /documentation/foundation/nsfilecoordinator/cancel()
url: https://developer.apple.com/documentation/foundation/nsfilecoordinator/cancel()
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# cancel()

*Instance Method*

Cancels any active file coordination calls.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func cancel()
```

## Discussion

Use this method to cancel any active calls to coordinate the reading or writing of a file. If the block passed to the file coordination call has not yet been executed—perhaps because the file coordinator is still waiting for a response from other file presenters—the file coordinator method stops waiting for a response, does not execute its block, and returns an error object with the error code [`NSUserCancelledError`](../nsusercancellederror-swift.var.md). However, if the block is already being executed, the file coordinator method does not return until the block finishes executing.

You can call this method from any thread of your application and it returns immediately without waiting for the file coordinator object to respond. Thus, when this method returns, you cannot assume that the read or write operation occurred or did not occur. (In fact, it is possible for this method to return while the file coordinator is in the middle of executing a block.) If you want to know whether the operation actually occurred, you must track it yourself by setting a flag when the block starts executing or by using some other means.

## See Also

### Coordinating File Operations Synchronously

- [`coordinate(readingItemAt:options:error:byAccessor:)`](coordinate(readingitemat_options_error_byaccessor_)~994407.md) — Initiates a read operation on a single file or directory using the specified options.
- [`coordinate(writingItemAt:options:error:byAccessor:)`](coordinate(writingitemat_options_error_byaccessor_)~ef4206.md) — Initiates a write operation on a single file or directory using the specified options.
- [`coordinate(readingItemAt:options:writingItemAt:options:error:byAccessor:)`](coordinate(readingitemat_options_writingitemat_options_error_byaccessor_)~3ac98f.md) — Initiates a read operation that contains a follow-up write operation.
- [`coordinate(writingItemAt:options:writingItemAt:options:error:byAccessor:)`](coordinate(writingitemat_options_writingitemat_options_error_byaccessor_)~b5ad78.md) — Initiates a write operation that involves a secondary write operation.
- [`prepare(forReadingItemsAt:options:writingItemsAt:options:error:byAccessor:)`](prepare(forreadingitemsat_options_writingitemsat_options_error_byaccessor_)~a34c59.md) — Prepare to read or write from multiple files in a single batch operation.
- [`item(at:willMoveTo:)`](item(at_willmoveto_)~ec0e41.md) — Announces that your app is moving a file to a new URL.
- [`item(at:didMoveTo:)`](item(at_didmoveto_)~8008aa.md) — Notifies relevant file presenters that the location of a file or directory changed.
