---
title: "AVCaptionRegion.DisplayAlignment"
path: /documentation/avfoundation/avcaptionregion/displayalignment-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcaptionregion/displayalignment-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaptionRegion.DisplayAlignment

*Enumeration*

Constants that indicate the alignment of lines in a region.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
enum DisplayAlignment
```

## Overview

When you insert a caption line, the region places it relative to existing lines. The system determines the order in which the region places lines by its block progression direction. For example, English captions’ block progression direction are top-to-bottom, while Japanese vertical captions use right-to-left.

## Topics

### Display alignments

- [`AVCaptionRegion.DisplayAlignment.before`](displayalignment-swift.enum/before.md) — An alignment that positions lines at the top of the block progression direction.
- [`AVCaptionRegion.DisplayAlignment.center`](displayalignment-swift.enum/center.md) — An alignment that positions lines in the middle of the block progression direction.
- [`AVCaptionRegion.DisplayAlignment.after`](displayalignment-swift.enum/after.md) — An alignment that positions lines at the bottom of the block progression direction.

### Initializers

- [`init(rawValue:)`](displayalignment-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the display alignment

- [`displayAlignment`](displayalignment-swift.property.md) — The alignment of lines for the region.
