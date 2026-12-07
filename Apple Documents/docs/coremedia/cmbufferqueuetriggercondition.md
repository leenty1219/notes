---
title: "CMBufferQueueTriggerCondition"
path: /documentation/coremedia/cmbufferqueuetriggercondition
url: https://developer.apple.com/documentation/coremedia/cmbufferqueuetriggercondition
kind: typealias
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueueTriggerCondition

*Type Alias*

A type to specify conditions to associate with a buffer queue trigger.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias CMBufferQueueTriggerCondition = Int32
```

## Discussion

For possible values, see [Buffer Trigger Conditions](buffer-trigger-conditions.md).

## See Also

### Managing Triggers

- [`CMBufferQueueInstallTriggerHandler(_:_:_:_:_:)`](cmbufferqueueinstalltriggerhandler(__________)~24d306.md) — Installs a trigger with a handler on a buffer queue.
- [`CMBufferQueueInstallTriggerHandlerWithIntegerThreshold(_:_:_:_:_:)`](cmbufferqueueinstalltriggerhandlerwithintegerthreshold(__________)~42a03f.md) — Installs a trigger with a handler and threshold on a buffer queue.
- [`CMBufferQueueTriggerHandler`](cmbufferqueuetriggerhandler.md) — A type alias for a trigger handler.
- [`CMBufferQueueTriggerToken`](cmbufferqueuetriggertoken.md) — A type alias for a trigger token.
- [Buffer Trigger Conditions](buffer-trigger-conditions.md) — The trigger conditions the framework supports.
- [`CMBufferQueueTestTrigger(_:triggerToken:)`](cmbufferqueuetesttrigger(__triggertoken_)~a29555.md) — Tests whether the trigger condition is true for the specified buffer queue.
- [`CMBufferQueueInstallTrigger(_:callback:refcon:condition:time:triggerTokenOut:)`](cmbufferqueueinstalltrigger(__callback_refcon_condition_time_triggertokenout_)~3b7c25.md) — Installs a trigger with a callback on a buffer queue.
- [`CMBufferQueueInstallTriggerWithIntegerThreshold(_:callback:refcon:condition:threshold:triggerTokenOut:)`](cmbufferqueueinstalltriggerwithintegerthreshold(__callback_refcon_condition_threshold_triggertokenout_)~64d680.md) — Installs a trigger with a callback and threshold on a buffer queue.
- [`CMBufferQueueTriggerCallback`](cmbufferqueuetriggercallback.md) — A callback for the system to invoke when a trigger condition becomes true.
