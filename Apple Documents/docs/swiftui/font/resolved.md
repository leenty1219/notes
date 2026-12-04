---
title: "Font.Resolved"
path: /documentation/swiftui/font/resolved
url: https://developer.apple.com/documentation/swiftui/font/resolved
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# Font.Resolved

*Structure*

A concrete font value.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct Resolved
```

## Overview

`Font.Resolved` is a concrete representation of a Font that can be shown, with a specific set of `EnvironmentValues`. A `Resolved` font will always map to the same CTFont on a given platform.

> **See Also**
>
> [`Font`](../font.md).

## Topics

### Instance Properties

- [`ctFont`](resolved/ctfont.md) — Returns the CTFont opaque type that represents a CoreText font object.
- [`isBold`](resolved/isbold.md) — Returns `true` if the resolved font has a bold trait according to CoreText or the font’s weight is semi-bold or greater.
- [`isItalic`](resolved/isitalic.md) — Returns `true` if the resolved font is italic.
- [`isLowercaseSmallCaps`](resolved/islowercasesmallcaps.md) — Returns `true` if the resolved font’s lowercased characters use small caps.
- [`isMonospaced`](resolved/ismonospaced.md) — Returns `true` if a resolved font is monospaced, false otherwise.
- [`isSmallCaps`](resolved/issmallcaps.md) — Returns `true` if all of the resolved font’s characters use small caps.
- [`isUppercaseSmallCaps`](resolved/isuppercasesmallcaps.md) — Returns `true` if the resolved font’s uppercased characters use small caps.
- [`leading`](resolved/leading.md) — The leading of a resolved font.
- [`pointSize`](resolved/pointsize.md) — The point size of a resolved font.
- [`weight`](resolved/weight.md) — The weight of a resolved font.
- [`width`](resolved/width.md) — The width of a resolved font.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
