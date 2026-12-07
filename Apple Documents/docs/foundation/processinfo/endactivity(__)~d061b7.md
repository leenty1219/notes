---
title: "endActivity(_:)"
path: /documentation/foundation/processinfo/endactivity(_:)
url: https://developer.apple.com/documentation/foundation/processinfo/endactivity(_:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# endActivity(_:)

*Instance Method*

Ends the given activity.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func endActivity(_ activity: any NSObjectProtocol)
```

## Parameters

- `activity`: An activity object returned by [`beginActivity(options:reason:)`](beginactivity(options_reason_)~a09b38.md).

## See Also

### Managing activities

- [`beginActivity(options:reason:)`](beginactivity(options_reason_)~a09b38.md) — Begin an activity using the given options and reason.
- [`performActivity(options:reason:using:)`](performactivity(options_reason_using_)~a3a990.md) — Synchronously perform an activity defined by a given block using the given options.
- [`performExpiringActivity(withReason:using:)`](performexpiringactivity(withreason_using_)~e9c8fc.md) — Performs the specified block asynchronously and notifies you if the process is about to be suspended.
- [`ProcessInfo.ActivityOptions`](activityoptions.md) — Option flags used with [`beginActivity(options:reason:)`](beginactivity(options_reason_)~a09b38.md) and [`performActivity(options:reason:using:)`](performactivity(options_reason_using_)~a3a990.md).
