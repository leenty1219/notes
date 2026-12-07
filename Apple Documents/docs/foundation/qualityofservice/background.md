---
title: "QualityOfService.background"
path: /documentation/foundation/qualityofservice/background
url: https://developer.apple.com/documentation/foundation/qualityofservice/background
kind: case
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# QualityOfService.background

*Case*

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case background
```

## Discussion

Used for work that is not user initiated or visible. In general, a user is unaware that this work is even happening. For example, pre-fetching content, search indexing, backups, or syncing of data with external systems.

## See Also

### Constants

- [`QualityOfService.userInteractive`](userinteractive.md)
- [`QualityOfService.userInitiated`](userinitiated.md)
- [`QualityOfService.utility`](utility.md)
- [`QualityOfService.default`](default.md)
