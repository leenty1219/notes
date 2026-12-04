---
title: "CVSenselSitingOffsets.Offset"
path: /documentation/corevideo/cvsenselsitingoffsets/offset
url: https://developer.apple.com/documentation/corevideo/cvsenselsitingoffsets/offset
kind: struct
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CVSenselSitingOffsets.Offset

*Structure*

Siting offset of a component, relative to pixel center.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct Offset
```

## Overview

A positive offset value indicates that the sensel/component lies to the right of or below the center of its pixel, while a negative value indicates that the sensel/component lies to the left of or above the center of its pixel. Horizontal and vertical offset magnitudes are respectively in terms of the spacing between horizontally and vertically-adjacent pixel centers.

## Topics

### Initializers

- [`init(horizontal:vertical:)`](offset/init(horizontal_vertical_)~23d36c.md)

### Instance Properties

- [`horizontal`](offset/horizontal.md)
- [`vertical`](offset/vertical.md)

### Type Properties

- [`zero`](offset/zero.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
