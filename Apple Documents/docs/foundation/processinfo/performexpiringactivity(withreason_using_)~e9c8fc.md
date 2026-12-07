---
title: "performExpiringActivity(withReason:using:)"
path: /documentation/foundation/processinfo/performexpiringactivity(withreason:using:)
url: https://developer.apple.com/documentation/foundation/processinfo/performexpiringactivity(withreason:using:)
kind: method
module: Foundation
platforms: "iOS 8.2+, iPadOS 8.2+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# performExpiringActivity(withReason:using:)

*Instance Method*

Performs the specified block asynchronously and notifies you if the process is about to be suspended.

**Availability:** iOS 8.2+, iPadOS 8.2+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func performExpiringActivity(withReason reason: String, using block: @escaping @Sendable (Bool) -> Void)
```

## Parameters

- `reason`: A string used in debugging to indicate the reason the activity began. This parameter must not be `nil` or an empty string.
- `block`: A block containing the work to be performed by the activity. The block has no return value and takes the following parameter:

  - **expired**: A Boolean indicating whether the process is about to be suspended. If the value is [`true`](../../swift/true.md), the process is about to be suspended so you should take whatever steps are needed to stop in progress work. If it is [`false`](../../swift/false.md), start the planned tasks.

## Discussion

Use this method to perform tasks when your process is executing in the background. This method queues `block` for asynchronous execution on a concurrent queue. When your process is in the background, the method tries to take a task assertion to ensure that your block has time to execute. If it is unable to take a task assertion, or if the time allotted for the task assertion expires, the system executes your block with the parameter set to [`true`](../../swift/true.md). If it is able to take the task assertion, it executes the block and passes [`false`](../../swift/false.md) for the expired parameter.

If your block is still executing and the system need to suspend the process, the system executes your block a second time with the `expired` parameter set to [`true`](../../swift/true.md). Your block must be prepared to handle this case. When the expired parameter is [`true`](../../swift/true.md), stop any in-progress tasks as quickly as possible.

## See Also

### Managing activities

- [`beginActivity(options:reason:)`](beginactivity(options_reason_)~a09b38.md) — Begin an activity using the given options and reason.
- [`endActivity(_:)`](endactivity(__)~d061b7.md) — Ends the given activity.
- [`performActivity(options:reason:using:)`](performactivity(options_reason_using_)~a3a990.md) — Synchronously perform an activity defined by a given block using the given options.
- [`ProcessInfo.ActivityOptions`](activityoptions.md) — Option flags used with [`beginActivity(options:reason:)`](beginactivity(options_reason_)~a09b38.md) and [`performActivity(options:reason:using:)`](performactivity(options_reason_using_)~a3a990.md).
