---
title: "new()"
path: /documentation/foundation/urlsessiondownloadtask/new()
url: https://developer.apple.com/documentation/foundation/urlsessiondownloadtask/new()
kind: method
module: Foundation
platforms: "iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)"
---

# new()

*Type Method*

Creates and initializes a download task.

**Availability:** iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)

```swift
class func new() -> Self
```

## Discussion

Don’t use this method to manually create download tasks. Instead, use the factory methods on [`URLSession`](../urlsession.md) to add tasks to an existing URL session.

## See Also

### Creating download tasks

- [`init()`](init().md) — Initializes a download task. *(deprecated)*
