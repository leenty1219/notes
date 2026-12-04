---
title: "writingIntent(with:options:)"
path: /documentation/foundation/nsfileaccessintent/writingintent(with:options:)
url: https://developer.apple.com/documentation/foundation/nsfileaccessintent/writingintent(with:options:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# writingIntent(with:options:)

*Type Method*

Returns a file access intent object for writing to the given URL with the provided options.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func writingIntent(with url: URL, options: NSFileCoordinator.WritingOptions = []) -> Self
```

## Parameters

- `url`: The URL of the document you intend to write to.
- `options`: The coordinated writing options. For a list of valid values, see [`NSFileCoordinator.WritingOptions`](../nsfilecoordinator/writingoptions.md) in the [`NSFileCoordinator`](../nsfilecoordinator.md).

## Return Value

A newly instantiated and configured file access intent object.

## Discussion

When calling a file coordinator’s [`coordinate(with:queue:byAccessor:)`](../nsfilecoordinator/coordinate(with_queue_byaccessor_)~5b8f66.md) method, you pass an array of file access intent objects. Each intent object represents a specific read or write operation on a single document or directory. Use `writingIntentWithURL:options:` to create an intent object suitable for writing.

## See Also

### Related Documentation

- [`coordinate(with:queue:byAccessor:)`](../nsfilecoordinator/coordinate(with_queue_byaccessor_)~5b8f66.md) — Performs a number of coordinated-read or -write operations asynchronously.

### Creating a File Access Intent

- [`readingIntent(with:options:)`](readingintent(with_options_)~496db7.md) — Returns a file access intent object for reading the given URL with the provided options.
