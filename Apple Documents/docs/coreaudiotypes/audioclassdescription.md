---
title: "AudioClassDescription"
path: /documentation/coreaudiotypes/audioclassdescription
url: https://developer.apple.com/documentation/coreaudiotypes/audioclassdescription
kind: struct
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# AudioClassDescription

*Structure*

A structure that describes an audio codec.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
struct AudioClassDescription
```

## Topics

### Accessing the Data

- [`mType`](audioclassdescription/mtype.md) — A four character code that a manufacturer defines for a codec type.
- [`mSubType`](audioclassdescription/msubtype.md) — A four character code that a manufacturer defines for a codec subtype.
- [`mManufacturer`](audioclassdescription/mmanufacturer.md) — A four character code that identifies a codec manufacturer.

### Initializers

- [`init()`](audioclassdescription/init().md) — Creates an empty audio class description.
- [`init(mType:mSubType:mManufacturer:)`](audioclassdescription/init(mtype_msubtype_mmanufacturer_)~d40881.md) — Creates an audio class description for the type, subtype, and manufacturer.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
