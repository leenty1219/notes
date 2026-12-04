---
title: "progress"
path: /documentation/foundation/progressreporting/progress
url: https://developer.apple.com/documentation/foundation/progressreporting/progress
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# progress

*Instance Property*

The progress object returned by the class.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var progress: Progress { get }
```

## Discussion

The progress object is usually setup at class initialization time and updated as work is completed. The [`progress`](progress.md) property is set only once. If another progress object is needed the caller should create a new instance of the custom class to represent the work.

### Special Considerations

The [`progress`](progress.md) property is only set once.
