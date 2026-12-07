---
title: "NSURLErrorCancelledReasonBackgroundUpdatesDisabled"
path: /documentation/foundation/nsurlerrorcancelledreasonbackgroundupdatesdisabled
url: https://developer.apple.com/documentation/foundation/nsurlerrorcancelledreasonbackgroundupdatesdisabled
kind: var
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURLErrorCancelledReasonBackgroundUpdatesDisabled

*Global Variable*

A reason that indicates the system canceled the background task because background tasks are disabled.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var NSURLErrorCancelledReasonBackgroundUpdatesDisabled: Int { get }
```

## See Also

### Cancellation reasons

- [`NSURLErrorCancelledReasonInsufficientSystemResources`](nsurlerrorcancelledreasoninsufficientsystemresources.md) — A reason that indicates the system canceled the background task because it lacks sufficient resources to perform the task.
- [`NSURLErrorCancelledReasonUserForceQuitApplication`](nsurlerrorcancelledreasonuserforcequitapplication.md) — A reason that indicates the system canceled the background task because the user force-quit the application.
