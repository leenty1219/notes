---
title: "negativeInfinity"
path: /documentation/coremedia/cmtime/negativeinfinity
url: https://developer.apple.com/documentation/coremedia/cmtime/negativeinfinity
kind: property
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# negativeInfinity

*Type Property*

A value that represents negative infinity.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
static let negativeInfinity: CMTime
```

## Discussion

Don’t test a time against this constant using (time == [`negativeInfinity`](negativeinfinity.md)) because there are many times that are also negative infinity. Use [`CMTIME_IS_NEGATIVEINFINITY(_:)`](../cmtime_is_negativeinfinity(__)~2b9f17.md) instead.

## See Also

### Constants

- [`zero`](zero.md) — A value that represents time zero.
- [`invalid`](invalid.md) — A value that represents an invalid time.
- [`indefinite`](indefinite.md) — A value that represents an indefinite time.
- [`positiveInfinity`](positiveinfinity.md) — A value that represents positive infinity.
