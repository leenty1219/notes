---
title: "CIImageAutoAdjustmentOption"
path: /documentation/coreimage/ciimageautoadjustmentoption
url: https://developer.apple.com/documentation/coreimage/ciimageautoadjustmentoption
kind: struct
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIImageAutoAdjustmentOption

*Structure*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
struct CIImageAutoAdjustmentOption
```

## Topics

### Initializers

- [`init(rawValue:)`](ciimageautoadjustmentoption/init(rawvalue_)~856649.md)

### Type Properties

- [`crop`](ciimageautoadjustmentoption/crop.md) — A key used to specify whether to return a filter that crops the image to focus on detected features.
- [`enhance`](ciimageautoadjustmentoption/enhance.md) — A key used to specify whether to return enhancement filters.
- [`features`](ciimageautoadjustmentoption/features.md) — A key used to specify an array of features that you want to apply enhancement and red eye filters to.
- [`level`](ciimageautoadjustmentoption/level.md) — A key used to specify whether to return a filter that rotates the image to keep a level perspective.
- [`redEye`](ciimageautoadjustmentoption/redeye.md) — A key used to specify whether to return a red eye filter.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
