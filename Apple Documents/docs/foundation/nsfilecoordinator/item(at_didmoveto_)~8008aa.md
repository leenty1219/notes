---
title: "item(at:didMoveTo:)"
path: /documentation/foundation/nsfilecoordinator/item(at:didmoveto:)
url: https://developer.apple.com/documentation/foundation/nsfilecoordinator/item(at:didmoveto:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# item(at:didMoveTo:)

*Instance Method*

Notifies relevant file presenters that the location of a file or directory changed.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func item(at oldURL: URL, didMoveTo newURL: URL)
```

## Parameters

- `oldURL`: The old location of the file or directory.
- `newURL`: The new location of the file or directory.

## Discussion

If you move or rename a file or directory as part of a write operation, call this method to notify relevant file presenters that the change occurred. This method calls the [`presentedItemDidMove(to:)`](../nsfilepresenter/presenteditemdidmove(to_)~cd382c.md) method for any of the item’s file presenters.  If the item is a directory, this method calls [`presentedItemDidMove(to:)`](../nsfilepresenter/presenteditemdidmove(to_)~cd382c.md) on the file presenters for the item’s contents. Finally, it calls [`presentedSubitem(at:didMoveTo:)`](../nsfilepresenter/presentedsubitem(at_didmoveto_)~3da5cd.md) on the file presenter of any directory containing the item.

You must call this method from a coordinated write block. Calling this method with the same URL in the `oldURL` and `newURL` parameters is harmless. This call must balance a call to [`item(at:willMoveTo:)`](item(at_willmoveto_)~ec0e41.md).

## See Also

### Coordinating File Operations Synchronously

- [`coordinate(readingItemAt:options:error:byAccessor:)`](coordinate(readingitemat_options_error_byaccessor_)~994407.md) — Initiates a read operation on a single file or directory using the specified options.
- [`coordinate(writingItemAt:options:error:byAccessor:)`](coordinate(writingitemat_options_error_byaccessor_)~ef4206.md) — Initiates a write operation on a single file or directory using the specified options.
- [`coordinate(readingItemAt:options:writingItemAt:options:error:byAccessor:)`](coordinate(readingitemat_options_writingitemat_options_error_byaccessor_)~3ac98f.md) — Initiates a read operation that contains a follow-up write operation.
- [`coordinate(writingItemAt:options:writingItemAt:options:error:byAccessor:)`](coordinate(writingitemat_options_writingitemat_options_error_byaccessor_)~b5ad78.md) — Initiates a write operation that involves a secondary write operation.
- [`prepare(forReadingItemsAt:options:writingItemsAt:options:error:byAccessor:)`](prepare(forreadingitemsat_options_writingitemsat_options_error_byaccessor_)~a34c59.md) — Prepare to read or write from multiple files in a single batch operation.
- [`item(at:willMoveTo:)`](item(at_willmoveto_)~ec0e41.md) — Announces that your app is moving a file to a new URL.
- [`cancel()`](cancel().md) — Cancels any active file coordination calls.
