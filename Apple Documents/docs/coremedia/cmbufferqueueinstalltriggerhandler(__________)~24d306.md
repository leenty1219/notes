---
title: "CMBufferQueueInstallTriggerHandler(_:_:_:_:_:)"
path: /documentation/coremedia/cmbufferqueueinstalltriggerhandler(_:_:_:_:_:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueueinstalltriggerhandler(_:_:_:_:_:)
kind: func
module: Core Media
platforms: "iOS 12.2+, iPadOS 12.2+, Mac Catalyst 13.1+, macOS 10.14.4+, tvOS 12.2+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueueInstallTriggerHandler(_:_:_:_:_:)

*Function*

Installs a trigger with a handler on a buffer queue.

**Availability:** iOS 12.2+, iPadOS 12.2+, Mac Catalyst 13.1+, macOS 10.14.4+, tvOS 12.2+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBufferQueueInstallTriggerHandler(_ queue: CMBufferQueue, _ condition: CMBufferQueueTriggerCondition, _ time: CMTime, _ triggerTokenOut: UnsafeMutablePointer<CMBufferQueueTriggerToken?>?, _ handler: CMBufferQueueTriggerHandler?) -> OSStatus
```

## See Also

### Managing Triggers

- [`CMBufferQueueInstallTriggerHandlerWithIntegerThreshold(_:_:_:_:_:)`](cmbufferqueueinstalltriggerhandlerwithintegerthreshold(__________)~42a03f.md) — Installs a trigger with a handler and threshold on a buffer queue.
- [`CMBufferQueueTriggerHandler`](cmbufferqueuetriggerhandler.md) — A type alias for a trigger handler.
- [`CMBufferQueueTriggerToken`](cmbufferqueuetriggertoken.md) — A type alias for a trigger token.
- [Buffer Trigger Conditions](buffer-trigger-conditions.md) — The trigger conditions the framework supports.
- [`CMBufferQueueTestTrigger(_:triggerToken:)`](cmbufferqueuetesttrigger(__triggertoken_)~a29555.md) — Tests whether the trigger condition is true for the specified buffer queue.
- [`CMBufferQueueInstallTrigger(_:callback:refcon:condition:time:triggerTokenOut:)`](cmbufferqueueinstalltrigger(__callback_refcon_condition_time_triggertokenout_)~3b7c25.md) — Installs a trigger with a callback on a buffer queue.
- [`CMBufferQueueInstallTriggerWithIntegerThreshold(_:callback:refcon:condition:threshold:triggerTokenOut:)`](cmbufferqueueinstalltriggerwithintegerthreshold(__callback_refcon_condition_threshold_triggertokenout_)~64d680.md) — Installs a trigger with a callback and threshold on a buffer queue.
- [`CMBufferQueueTriggerCallback`](cmbufferqueuetriggercallback.md) — A callback for the system to invoke when a trigger condition becomes true.
- [`CMBufferQueueTriggerCondition`](cmbufferqueuetriggercondition.md) — A type to specify conditions to associate with a buffer queue trigger.
