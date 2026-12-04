---
title: "readingIntent(with:options:)"
path: /documentation/foundation/nsfileaccessintent/readingintent(with:options:)
url: https://developer.apple.com/documentation/foundation/nsfileaccessintent/readingintent(with:options:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# readingIntent(with:options:)

*Type Method*

Returns a file access intent object for reading the given URL with the provided options.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func readingIntent(with url: URL, options: NSFileCoordinator.ReadingOptions = []) -> Self
```

## Parameters

- `url`: The URL of the document you intend to read from.
- `options`: The coordinated reading options. For a list of valid values, see [`NSFileCoordinator.ReadingOptions`](../nsfilecoordinator/readingoptions.md) in the [`NSFileCoordinator`](../nsfilecoordinator.md).

## Return Value

A newly instantiated and configured file access intent object.

## Discussion

When calling a file coordinator’s [`coordinate(with:queue:byAccessor:)`](../nsfilecoordinator/coordinate(with_queue_byaccessor_)~5b8f66.md) method, you pass an array of file access intent objects. Each intent object represents a specific read or write operation on a single document or directory. Use `readingIntentWithURL:options:` to create an intent object suitable for reading.

## See Also

### Related Documentation

- [`coordinate(with:queue:byAccessor:)`](../nsfilecoordinator/coordinate(with_queue_byaccessor_)~5b8f66.md) — Performs a number of coordinated-read or -write operations asynchronously.

### Creating a File Access Intent

- [`writingIntent(with:options:)`](writingintent(with_options_)~7ca5f9.md) — Returns a file access intent object for writing to the given URL with the provided options.
