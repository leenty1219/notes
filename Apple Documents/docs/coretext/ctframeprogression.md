---
title: "CTFrameProgression"
path: /documentation/coretext/ctframeprogression
url: https://developer.apple.com/documentation/coretext/ctframeprogression
kind: enum
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFrameProgression

*Enumeration*

Constants that specify frame progression types.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CTFrameProgression
```

## Overview

The lines of text within a frame may stack for either horizontal or vertical text. Values are enumerated for each stacking type supported by [`CTFrameProgression`](ctframeprogression.md). Frames with a progression type that specifies vertical text rotate lines 90 degrees counterclockwise during drawing.

## Topics

### Constants

- [`CTFrameProgression.topToBottom`](ctframeprogression/toptobottom.md) — Lines stack top to bottom for horizontal text.
- [`CTFrameProgression.rightToLeft`](ctframeprogression/righttoleft.md) — Lines stack right to left for vertical text.
- [`CTFrameProgression.leftToRight`](ctframeprogression/lefttoright.md) — Lines stack left to right for vertical text.

### Initializers

- [`init(rawValue:)`](ctframeprogression/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`kCTFrameProgressionAttributeName`](kctframeprogressionattributename.md) — Specifies progression for a frame.
- [`kCTFramePathFillRuleAttributeName`](kctframepathfillruleattributename.md) — The key used to specify the fill rule for a frame.
- [`kCTFramePathWidthAttributeName`](kctframepathwidthattributename.md) — The key used to specify the frame width.
- [`kCTFrameClippingPathsAttributeName`](kctframeclippingpathsattributename.md) — Specifies array of paths to clip frame.
- [`kCTFramePathClippingPathAttributeName`](kctframepathclippingpathattributename.md) — Specifies clipping path.
