---
title: "NSBackgroundActivityScheduler.Result"
path: /documentation/foundation/nsbackgroundactivityscheduler/result
url: https://developer.apple.com/documentation/foundation/nsbackgroundactivityscheduler/result
kind: enum
module: Foundation
platforms: "macOS 10.10+"
---

# NSBackgroundActivityScheduler.Result

*Enumeration*

These constants indicate whether background activity has been completed successfully or whether additional processing should be deferred until a more optimal time.

**Availability:** macOS 10.10+

```swift
enum Result
```

## Topics

### Constants

- [`NSBackgroundActivityScheduler.Result.finished`](result/finished.md) — The activity has finished executing. If the activity repeats, the next invocation is scheduled by the system.
- [`NSBackgroundActivityScheduler.Result.deferred`](result/deferred.md) — System conditions have changed since the time the activity began executing, and deferral of additional work is recommended.

### Initializers

- [`init(rawValue:)`](result/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`QualityOfService`](../qualityofservice.md) — Constants that indicate the nature and importance of work to the system.
