---
title: "AudioValueRange"
path: /documentation/coreaudiotypes/audiovaluerange
url: https://developer.apple.com/documentation/coreaudiotypes/audiovaluerange
kind: struct
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.1+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# AudioValueRange

*Structure*

A structure that represents a continuous range of values.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.1+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
struct AudioValueRange
```

## Topics

### Inspecting a range

- [`mMaximum`](audiovaluerange/mmaximum.md) — The maximum value.
- [`mMinimum`](audiovaluerange/mminimum.md) — The minimum value.

### Initializers

- [`init()`](audiovaluerange/init().md)
- [`init(mMinimum:mMaximum:)`](audiovaluerange/init(mminimum_mmaximum_)~a147ac.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Values

- [`AudioValueTranslation`](audiovaluetranslation.md) — A structure that stores buffers to use in translation operations.
