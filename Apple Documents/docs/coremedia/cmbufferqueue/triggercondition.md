---
title: "CMBufferQueue.TriggerCondition"
path: /documentation/coremedia/cmbufferqueue/triggercondition
url: https://developer.apple.com/documentation/coremedia/cmbufferqueue/triggercondition
kind: enum
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueue.TriggerCondition

*Enumeration*

An enumeration of trigger conditions.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum TriggerCondition
```

## Topics

### Conditions

- [`CMBufferQueue.TriggerCondition.whenBufferCountBecomesGreaterThan(_:)`](triggercondition/whenbuffercountbecomesgreaterthan(__)~a65c74.md)
- [`CMBufferQueue.TriggerCondition.whenBufferCountBecomesLessThan(_:)`](triggercondition/whenbuffercountbecomeslessthan(__)~494055.md)
- [`CMBufferQueue.TriggerCondition.whenDataBecomesReady`](triggercondition/whendatabecomesready.md)
- [`CMBufferQueue.TriggerCondition.whenDurationBecomesGreaterThan(_:)`](triggercondition/whendurationbecomesgreaterthan(__)~26c1fe.md)
- [`CMBufferQueue.TriggerCondition.whenDurationBecomesGreaterThanOrEqualTo(_:)`](triggercondition/whendurationbecomesgreaterthanorequalto(__)~91e958.md)
- [`CMBufferQueue.TriggerCondition.whenDurationBecomesLessThan(_:)`](triggercondition/whendurationbecomeslessthan(__)~19eabd.md)
- [`CMBufferQueue.TriggerCondition.whenDurationBecomesLessThanOrEqualTo(_:)`](triggercondition/whendurationbecomeslessthanorequalto(__)~1060f8.md)
- [`CMBufferQueue.TriggerCondition.whenEndOfDataReached`](triggercondition/whenendofdatareached.md)
- [`CMBufferQueue.TriggerCondition.whenMaxPresentationTimeStampChanges`](triggercondition/whenmaxpresentationtimestampchanges.md)
- [`CMBufferQueue.TriggerCondition.whenMinPresentationTimeStampChanges`](triggercondition/whenminpresentationtimestampchanges.md)
- [`CMBufferQueue.TriggerCondition.whenReset`](triggercondition/whenreset.md)

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing Triggers

- [`installTrigger(condition:_:)`](installtrigger(condition___)~723faa.md) — Installs a trigger on the queue.
- [`removeTrigger(_:)`](removetrigger(__)~70f806.md) — Removes a trigger from the queue.
- [`testTrigger(_:)`](testtrigger(__)~26bd34.md) — Tests a trigger condition.
- [`CMBufferQueue.TriggerToken`](triggertoken.md) — A type alias for a trigger token.
