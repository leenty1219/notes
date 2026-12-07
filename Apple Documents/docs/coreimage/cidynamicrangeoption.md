---
title: "CIDynamicRangeOption"
path: /documentation/coreimage/cidynamicrangeoption
url: https://developer.apple.com/documentation/coreimage/cidynamicrangeoption
kind: struct
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIDynamicRangeOption

*Structure*

An enum string type that your code can use to select different System Tone Mapping modes.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
struct CIDynamicRangeOption
```

## Overview

These options are consistent with the analogous options available in Core Graphics, Core Animation, AppKit, UIKit, and SwiftUI, In Core Image, this option can be set on the `CISystemToneMap` filter.

## Topics

### Enumeration Cases

- [`standard`](cidynamicrangeoption/standard.md) — Use Standard dynamic range.
- [`constrainedHigh`](cidynamicrangeoption/constrainedhigh.md) — Use extended dynamic range, but brightness is modulated to optimize for co-existence with other composited content.
- [`high`](cidynamicrangeoption/high.md) — Use High dynamic range.

### Initializers

- [`init(rawValue:)`](cidynamicrangeoption/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
