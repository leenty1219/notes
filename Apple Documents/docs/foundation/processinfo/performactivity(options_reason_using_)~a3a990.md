---
title: "performActivity(options:reason:using:)"
path: /documentation/foundation/processinfo/performactivity(options:reason:using:)
url: https://developer.apple.com/documentation/foundation/processinfo/performactivity(options:reason:using:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# performActivity(options:reason:using:)

*Instance Method*

Synchronously perform an activity defined by a given block using the given options.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func performActivity(options: ProcessInfo.ActivityOptions = [], reason: String, using block: @escaping () -> Void)
```

## Parameters

- `options`: Options for the activity. See [`ProcessInfo.ActivityOptions`](activityoptions.md) for possible values.
- `reason`: A string used in debugging to indicate the reason the activity began.
- `block`: A block containing the work to be performed by the activity.

## Discussion

The activity will be automatically ended after `block` returns.

## See Also

### Managing activities

- [`beginActivity(options:reason:)`](beginactivity(options_reason_)~a09b38.md) — Begin an activity using the given options and reason.
- [`endActivity(_:)`](endactivity(__)~d061b7.md) — Ends the given activity.
- [`performExpiringActivity(withReason:using:)`](performexpiringactivity(withreason_using_)~e9c8fc.md) — Performs the specified block asynchronously and notifies you if the process is about to be suspended.
- [`ProcessInfo.ActivityOptions`](activityoptions.md) — Option flags used with [`beginActivity(options:reason:)`](beginactivity(options_reason_)~a09b38.md) and [`performActivity(options:reason:using:)`](performactivity(options_reason_using_)~a3a990.md).
