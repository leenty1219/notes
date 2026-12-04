---
title: "NSBundleResourceRequestLoadingPriorityUrgent"
path: /documentation/foundation/nsbundleresourcerequestloadingpriorityurgent
url: https://developer.apple.com/documentation/foundation/nsbundleresourcerequestloadingpriorityurgent
kind: var
module: Foundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# NSBundleResourceRequestLoadingPriorityUrgent

*Global Variable*

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
let NSBundleResourceRequestLoadingPriorityUrgent: Double
```

## Discussion

A special value for loading priority informing the system that the user cannot continue until the resources marked with the tags managed by the request are downloaded. The system will dedicate the maximum amount of capacity to completing the resource request.

## See Also

### Setting the download priority

- [`loadingPriority`](nsbundleresourcerequest/loadingpriority.md) — A hint to the system of the relative priority of the resource request. *(deprecated)*
