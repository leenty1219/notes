---
title: "kCMBufferQueueError_InvalidCMBufferCallbacksStruct"
path: /documentation/coremedia/kcmbufferqueueerror_invalidcmbuffercallbacksstruct
url: https://developer.apple.com/documentation/coremedia/kcmbufferqueueerror_invalidcmbuffercallbacksstruct
kind: var
module: Core Media
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCMBufferQueueError_InvalidCMBufferCallbacksStruct

*Global Variable*

The format of a callbacks structure isn’t correct.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCMBufferQueueError_InvalidCMBufferCallbacksStruct: OSStatus { get }
```

## Discussion

Indicates that the [`version`](cmbuffercallbacks/version.md) isn’t `0`, or getDuration is NULL.

## See Also

### Error Codes

- [`kCMBufferQueueError_AllocationFailed`](kcmbufferqueueerror_allocationfailed.md) — The system failed to allocate memory.
- [`kCMBufferQueueError_RequiredParameterMissing`](kcmbufferqueueerror_requiredparametermissing.md) — You failed to provide a valid value for a required parameter.
- [`kCMBufferQueueError_EnqueueAfterEndOfData`](kcmbufferqueueerror_enqueueafterendofdata.md) — You attempted to enqueue a buffer on a queue that disallows it.
- [`kCMBufferQueueError_QueueIsFull`](kcmbufferqueueerror_queueisfull.md) — You attempted to enqueue a buffer on a queue that’s full.
- [`kCMBufferQueueError_BadTriggerDuration`](kcmbufferqueueerror_badtriggerduration.md) — You specified an invalid trigger duration.
- [`kCMBufferQueueError_CannotModifyQueueFromTriggerCallback`](kcmbufferqueueerror_cannotmodifyqueuefromtriggercallback.md) — A trigger callback attempted to modify a queue.
- [`kCMBufferQueueError_InvalidTriggerCondition`](kcmbufferqueueerror_invalidtriggercondition.md) — You specified an invalid trigger condition.
- [`kCMBufferQueueError_InvalidTriggerToken`](kcmbufferqueueerror_invalidtriggertoken.md) — You specified a trigger token that isn’t a trigger currently associated with this queue.
- [`kCMBufferQueueError_InvalidBuffer`](kcmbufferqueueerror_invalidbuffer.md) — A buffer validation callback rejected the buffer.
