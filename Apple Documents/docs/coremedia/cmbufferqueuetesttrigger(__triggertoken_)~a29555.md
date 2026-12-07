---
title: "CMBufferQueueTestTrigger(_:triggerToken:)"
path: /documentation/coremedia/cmbufferqueuetesttrigger(_:triggertoken:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueuetesttrigger(_:triggertoken:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueueTestTrigger(_:triggerToken:)

*Function*

Tests whether the trigger condition is true for the specified buffer queue.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBufferQueueTestTrigger(_ queue: CMBufferQueue, triggerToken: CMBufferQueueTriggerToken) -> Bool
```

## Parameters

- `queue`: `CMBufferQueue` on which the trigger is tested.
- `triggerToken`: Trigger to test.

## Return Value

A Boolean indicating whether the trigger condition is True.

## Discussion

[CMBufferQueue](cmbufferqueue-api.md) always returns the condition’s current status. The trigger callback will only be called when the condition goes from false to true. The `triggerToken` must be one that has been installed on this queue.

## See Also

### Managing Triggers

- [`CMBufferQueueInstallTriggerHandler(_:_:_:_:_:)`](cmbufferqueueinstalltriggerhandler(__________)~24d306.md) — Installs a trigger with a handler on a buffer queue.
- [`CMBufferQueueInstallTriggerHandlerWithIntegerThreshold(_:_:_:_:_:)`](cmbufferqueueinstalltriggerhandlerwithintegerthreshold(__________)~42a03f.md) — Installs a trigger with a handler and threshold on a buffer queue.
- [`CMBufferQueueTriggerHandler`](cmbufferqueuetriggerhandler.md) — A type alias for a trigger handler.
- [`CMBufferQueueTriggerToken`](cmbufferqueuetriggertoken.md) — A type alias for a trigger token.
- [Buffer Trigger Conditions](buffer-trigger-conditions.md) — The trigger conditions the framework supports.
- [`CMBufferQueueInstallTrigger(_:callback:refcon:condition:time:triggerTokenOut:)`](cmbufferqueueinstalltrigger(__callback_refcon_condition_time_triggertokenout_)~3b7c25.md) — Installs a trigger with a callback on a buffer queue.
- [`CMBufferQueueInstallTriggerWithIntegerThreshold(_:callback:refcon:condition:threshold:triggerTokenOut:)`](cmbufferqueueinstalltriggerwithintegerthreshold(__callback_refcon_condition_threshold_triggertokenout_)~64d680.md) — Installs a trigger with a callback and threshold on a buffer queue.
- [`CMBufferQueueTriggerCallback`](cmbufferqueuetriggercallback.md) — A callback for the system to invoke when a trigger condition becomes true.
- [`CMBufferQueueTriggerCondition`](cmbufferqueuetriggercondition.md) — A type to specify conditions to associate with a buffer queue trigger.
