---
title: "NSURLErrorCancelledReasonUserForceQuitApplication"
path: /documentation/foundation/nsurlerrorcancelledreasonuserforcequitapplication
url: https://developer.apple.com/documentation/foundation/nsurlerrorcancelledreasonuserforcequitapplication
kind: var
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURLErrorCancelledReasonUserForceQuitApplication

*Global Variable*

A reason that indicates the system canceled the background task because the user force-quit the application.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var NSURLErrorCancelledReasonUserForceQuitApplication: Int { get }
```

## See Also

### Cancellation reasons

- [`NSURLErrorCancelledReasonBackgroundUpdatesDisabled`](nsurlerrorcancelledreasonbackgroundupdatesdisabled.md) — A reason that indicates the system canceled the background task because background tasks are disabled.
- [`NSURLErrorCancelledReasonInsufficientSystemResources`](nsurlerrorcancelledreasoninsufficientsystemresources.md) — A reason that indicates the system canceled the background task because it lacks sufficient resources to perform the task.
