---
title: "CVImageChromaField.FieldLocation"
path: /documentation/corevideo/cvimagechromafield/fieldlocation-swift.enum
url: https://developer.apple.com/documentation/corevideo/cvimagechromafield/fieldlocation-swift.enum
kind: enum
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CVImageChromaField.FieldLocation

*Enumeration*

Indicates chroma sample location for progressive-scan & interlaced image data.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum FieldLocation
```

## Topics

### Enumeration Cases

- [`CVImageChromaField.FieldLocation.interlaced(top:bottom:)`](fieldlocation-swift.enum/interlaced(top_bottom_)~8e1259.md)
- [`CVImageChromaField.FieldLocation.progressive(_:)`](fieldlocation-swift.enum/progressive(__)~be90b5.md)

## Relationships

### Conforms To

- [`CVAttachmentValueRepresentable`](../cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
