---
title: "loadingPriority"
path: /documentation/foundation/nsbundleresourcerequest/loadingpriority
url: https://developer.apple.com/documentation/foundation/nsbundleresourcerequest/loadingpriority
kind: property
module: Foundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# loadingPriority

*Instance Property*

A hint to the system of the relative priority of the resource request.

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
var loadingPriority: Double { get set }
```

## Discussion

Possible values are between `0.0` and `1.0` or the special constant [`NSBundleResourceRequestLoadingPriorityUrgent`](../nsbundleresourcerequestloadingpriorityurgent.md). The default is `0.5`. The system will attempt to give higher priority to requests with higher values. You can change the priority at any time, including during downloading of the managed resources.

## See Also

### Setting the download priority

- [`NSBundleResourceRequestLoadingPriorityUrgent`](../nsbundleresourcerequestloadingpriorityurgent.md) *(deprecated)*
