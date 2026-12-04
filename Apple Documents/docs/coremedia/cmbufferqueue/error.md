---
title: "CMBufferQueue.Error"
path: /documentation/coremedia/cmbufferqueue/error
url: https://developer.apple.com/documentation/coremedia/cmbufferqueue/error
kind: struct
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueue.Error

*Structure*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Error
```

## Topics

### Type Properties

- [`allocationFailed`](error/allocationfailed.md)
- [`badTriggerDuration`](error/badtriggerduration.md)
- [`cannotModifyQueueFromTriggerCallback`](error/cannotmodifyqueuefromtriggercallback.md)
- [`enqueueAfterEndOfData`](error/enqueueafterendofdata.md)
- [`invalidBuffer`](error/invalidbuffer.md)
- [`invalidCMBufferCallbacksStruct`](error/invalidcmbuffercallbacksstruct.md)
- [`invalidTriggerCondition`](error/invalidtriggercondition.md)
- [`invalidTriggerToken`](error/invalidtriggertoken.md)
- [`queueIsFull`](error/queueisfull.md)
- [`requiredParameterMissing`](error/requiredparametermissing.md)

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CMBufferQueue.Buffers`](buffers-swift.struct.md) — A sequence of `CMBuffer`s.
- [`CMBufferQueue.Handlers`](handlers.md)
