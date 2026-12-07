---
title: "NSURLErrorCancelledReasonInsufficientSystemResources"
path: /documentation/foundation/nsurlerrorcancelledreasoninsufficientsystemresources
url: https://developer.apple.com/documentation/foundation/nsurlerrorcancelledreasoninsufficientsystemresources
kind: var
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURLErrorCancelledReasonInsufficientSystemResources

*Global Variable*

A reason that indicates the system canceled the background task because it lacks sufficient resources to perform the task.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var NSURLErrorCancelledReasonInsufficientSystemResources: Int { get }
```

## Discussion

This error results from factors including (but not limited to) battery capacity, thermal condition, network connectivity, and cellular data plan.

## See Also

### Cancellation reasons

- [`NSURLErrorCancelledReasonBackgroundUpdatesDisabled`](nsurlerrorcancelledreasonbackgroundupdatesdisabled.md) — A reason that indicates the system canceled the background task because background tasks are disabled.
- [`NSURLErrorCancelledReasonUserForceQuitApplication`](nsurlerrorcancelledreasonuserforcequitapplication.md) — A reason that indicates the system canceled the background task because the user force-quit the application.
