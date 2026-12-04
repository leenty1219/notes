---
title: "beginActivity(options:reason:)"
path: /documentation/foundation/processinfo/beginactivity(options:reason:)
url: https://developer.apple.com/documentation/foundation/processinfo/beginactivity(options:reason:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# beginActivity(options:reason:)

*Instance Method*

Begin an activity using the given options and reason.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func beginActivity(options: ProcessInfo.ActivityOptions = [], reason: String) -> any NSObjectProtocol
```

## Parameters

- `options`: Options for the activity. See [`ProcessInfo.ActivityOptions`](activityoptions.md) for possible values.
- `reason`: A string used in debugging to indicate the reason the activity began.

## Return Value

An object token representing the activity.

## Discussion

Indicate completion of the activity by calling [`endActivity(_:)`](endactivity(__)~d061b7.md) passing the returned object as the argument.

## See Also

### Managing activities

- [`endActivity(_:)`](endactivity(__)~d061b7.md) — Ends the given activity.
- [`performActivity(options:reason:using:)`](performactivity(options_reason_using_)~a3a990.md) — Synchronously perform an activity defined by a given block using the given options.
- [`performExpiringActivity(withReason:using:)`](performexpiringactivity(withreason_using_)~e9c8fc.md) — Performs the specified block asynchronously and notifies you if the process is about to be suspended.
- [`ProcessInfo.ActivityOptions`](activityoptions.md) — Option flags used with [`beginActivity(options:reason:)`](beginactivity(options_reason_)~a09b38.md) and [`performActivity(options:reason:using:)`](performactivity(options_reason_using_)~a3a990.md).
