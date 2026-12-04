---
title: "CGPatternTiling"
path: /documentation/coregraphics/cgpatterntiling
url: https://developer.apple.com/documentation/coregraphics/cgpatterntiling
kind: enum
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPatternTiling

*Enumeration*

Different methods for rendering a tiled pattern.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CGPatternTiling
```

## Topics

### Constants

- [`CGPatternTiling.noDistortion`](cgpatterntiling/nodistortion.md) — The pattern cell is not distorted when painted.The spacing between pattern cells may vary by as much as 1 devicepixel.
- [`CGPatternTiling.constantSpacingMinimalDistortion`](cgpatterntiling/constantspacingminimaldistortion.md) — Pattern cells are spaced consistently. Thepattern cell may be distorted by as much as 1 device pixel whenthe pattern is painted.
- [`CGPatternTiling.constantSpacing`](cgpatterntiling/constantspacing.md) — Pattern cells are spaced consistently, as with [`CGPatternTiling.constantSpacingMinimalDistortion`](cgpatterntiling/constantspacingminimaldistortion.md).The pattern cell may be distorted additionally to permit a moreefficient implementat...

### Initializers

- [`init(rawValue:)`](cgpatterntiling/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
