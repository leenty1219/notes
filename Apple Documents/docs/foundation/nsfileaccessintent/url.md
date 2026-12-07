---
title: "url"
path: /documentation/foundation/nsfileaccessintent/url
url: https://developer.apple.com/documentation/foundation/nsfileaccessintent/url
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# url

*Instance Property*

The current URL for the item managed by the file access intent instance. (read-only)

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var url: URL { get }
```

## Discussion

Always use the URL returned by this property inside the accessor block of a file coordinator’s [`coordinate(with:queue:byAccessor:)`](../nsfilecoordinator/coordinate(with_queue_byaccessor_)~5b8f66.md) method. This property’s value may be different from the original URL, because the item was either moved or renamed while the file coordinator waited for access.

## See Also

### Related Documentation

- [`coordinate(with:queue:byAccessor:)`](../nsfilecoordinator/coordinate(with_queue_byaccessor_)~5b8f66.md) — Performs a number of coordinated-read or -write operations asynchronously.
