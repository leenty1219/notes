---
title: "positiveInfinity"
path: /documentation/coremedia/cmtime/positiveinfinity
url: https://developer.apple.com/documentation/coremedia/cmtime/positiveinfinity
kind: property
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# positiveInfinity

*Type Property*

A value that represents positive infinity.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
static let positiveInfinity: CMTime
```

## Discussion

Don’t test a time against this constant using (time == [`positiveInfinity`](positiveinfinity.md)) because there are many times that are also positive infinity. Use [`CMTIME_IS_POSITIVEINFINITY(_:)`](../cmtime_is_positiveinfinity(__)~1eb6af.md) instead.

## See Also

### Constants

- [`zero`](zero.md) — A value that represents time zero.
- [`invalid`](invalid.md) — A value that represents an invalid time.
- [`indefinite`](indefinite.md) — A value that represents an indefinite time.
- [`negativeInfinity`](negativeinfinity.md) — A value that represents negative infinity.
