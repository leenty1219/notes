---
title: "CMMotionActivityConfidence"
path: /documentation/coremotion/cmmotionactivityconfidence
url: https://developer.apple.com/documentation/coremotion/cmmotionactivityconfidence
kind: enum
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMMotionActivityConfidence

*Enumeration*

The confidence that the motion data is accurate.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
enum CMMotionActivityConfidence
```

## Topics

### Constants

- [`CMMotionActivityConfidence.low`](cmmotionactivityconfidence/low.md) — Confidence is low.
- [`CMMotionActivityConfidence.medium`](cmmotionactivityconfidence/medium.md) — Confidence is good.
- [`CMMotionActivityConfidence.high`](cmmotionactivityconfidence/high.md) — Confidence is high.

### Initializers

- [`init(rawValue:)`](cmmotionactivityconfidence/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting Metadata for the Motion

- [`startDate`](cmmotionactivity/startdate.md) — The time at which the change in motion occurred.
- [`confidence`](cmmotionactivity/confidence.md) — The confidence in the assessment of the motion type.
