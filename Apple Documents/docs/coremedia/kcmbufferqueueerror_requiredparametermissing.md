---
title: "kCMBufferQueueError_RequiredParameterMissing"
path: /documentation/coremedia/kcmbufferqueueerror_requiredparametermissing
url: https://developer.apple.com/documentation/coremedia/kcmbufferqueueerror_requiredparametermissing
kind: var
module: Core Media
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCMBufferQueueError_RequiredParameterMissing

*Global Variable*

You failed to provide a valid value for a required parameter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCMBufferQueueError_RequiredParameterMissing: OSStatus { get }
```

## See Also

### Error Codes

- [`kCMBufferQueueError_AllocationFailed`](kcmbufferqueueerror_allocationfailed.md) — The system failed to allocate memory.
- [`kCMBufferQueueError_InvalidCMBufferCallbacksStruct`](kcmbufferqueueerror_invalidcmbuffercallbacksstruct.md) — The format of a callbacks structure isn’t correct.
- [`kCMBufferQueueError_EnqueueAfterEndOfData`](kcmbufferqueueerror_enqueueafterendofdata.md) — You attempted to enqueue a buffer on a queue that disallows it.
- [`kCMBufferQueueError_QueueIsFull`](kcmbufferqueueerror_queueisfull.md) — You attempted to enqueue a buffer on a queue that’s full.
- [`kCMBufferQueueError_BadTriggerDuration`](kcmbufferqueueerror_badtriggerduration.md) — You specified an invalid trigger duration.
- [`kCMBufferQueueError_CannotModifyQueueFromTriggerCallback`](kcmbufferqueueerror_cannotmodifyqueuefromtriggercallback.md) — A trigger callback attempted to modify a queue.
- [`kCMBufferQueueError_InvalidTriggerCondition`](kcmbufferqueueerror_invalidtriggercondition.md) — You specified an invalid trigger condition.
- [`kCMBufferQueueError_InvalidTriggerToken`](kcmbufferqueueerror_invalidtriggertoken.md) — You specified a trigger token that isn’t a trigger currently associated with this queue.
- [`kCMBufferQueueError_InvalidBuffer`](kcmbufferqueueerror_invalidbuffer.md) — A buffer validation callback rejected the buffer.
