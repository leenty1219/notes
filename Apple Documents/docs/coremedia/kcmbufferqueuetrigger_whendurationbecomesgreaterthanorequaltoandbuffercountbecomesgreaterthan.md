---
title: "kCMBufferQueueTrigger_WhenDurationBecomesGreaterThanOrEqualToAndBufferCountBecomesGreaterThan"
path: /documentation/coremedia/kcmbufferqueuetrigger_whendurationbecomesgreaterthanorequaltoandbuffercountbecomesgreaterthan
url: https://developer.apple.com/documentation/coremedia/kcmbufferqueuetrigger_whendurationbecomesgreaterthanorequaltoandbuffercountbecomesgreaterthan
kind: var
module: Core Media
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCMBufferQueueTrigger_WhenDurationBecomesGreaterThanOrEqualToAndBufferCountBecomesGreaterThan

*Global Variable*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCMBufferQueueTrigger_WhenDurationBecomesGreaterThanOrEqualToAndBufferCountBecomesGreaterThan: CMBufferQueueTriggerCondition { get }
```

## See Also

### Constants

- [`kCMBufferQueueTrigger_WhenDurationBecomesLessThan`](kcmbufferqueuetrigger_whendurationbecomeslessthan.md) — Trigger fires when queue duration becomes less than the specified duration.
- [`kCMBufferQueueTrigger_WhenDurationBecomesLessThanOrEqualTo`](kcmbufferqueuetrigger_whendurationbecomeslessthanorequalto.md) — Trigger fires when queue duration becomes less than or equal to the specified duration.
- [`kCMBufferQueueTrigger_WhenDurationBecomesGreaterThan`](kcmbufferqueuetrigger_whendurationbecomesgreaterthan.md) — Trigger fires when queue duration becomes greater than the specified duration.
- [`kCMBufferQueueTrigger_WhenDurationBecomesGreaterThanOrEqualTo`](kcmbufferqueuetrigger_whendurationbecomesgreaterthanorequalto.md) — Trigger fires when queue duration becomes greater than or equal to the specified duration.
- [`kCMBufferQueueTrigger_WhenMinPresentationTimeStampChanges`](kcmbufferqueuetrigger_whenminpresentationtimestampchanges.md) — Trigger fires when the minimum presentation timestamp changes (triggerDuration is ignored).
- [`kCMBufferQueueTrigger_WhenMaxPresentationTimeStampChanges`](kcmbufferqueuetrigger_whenmaxpresentationtimestampchanges.md) — Trigger fires when the maximum presentation timestamp changes (triggerDuration is ignored).
- [`kCMBufferQueueTrigger_WhenDataBecomesReady`](kcmbufferqueuetrigger_whendatabecomesready.md) — Trigger fires when next dequeueable buffer becomes ready (that is, [`CMBufferQueueDequeueIfDataReady(_:)`](cmbufferqueuedequeueifdataready(__)~718535.md) will now succeed).  (triggerDuration is ignored.)
- [`kCMBufferQueueTrigger_WhenEndOfDataReached`](kcmbufferqueuetrigger_whenendofdatareached.md) — Trigger fires when CMBufferQueueIsAtEndOfData’s condition becomes true.  (triggerDuration is ignored.)
- [`kCMBufferQueueTrigger_WhenReset`](kcmbufferqueuetrigger_whenreset.md) — Trigger fires when CMBufferQueueReset called.  (triggerDuration is ignored.)
- [`kCMBufferQueueTrigger_WhenBufferCountBecomesLessThan`](kcmbufferqueuetrigger_whenbuffercountbecomeslessthan.md) — Trigger fires when buffer count becomes less than the specified threshold number.
- [`kCMBufferQueueTrigger_WhenBufferCountBecomesGreaterThan`](kcmbufferqueuetrigger_whenbuffercountbecomesgreaterthan.md) — Trigger fires when buffer count becomes > the specified threshold number.
