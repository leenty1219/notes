---
title: "zero"
path: /documentation/coremedia/cmtime/zero
url: https://developer.apple.com/documentation/coremedia/cmtime/zero
kind: property
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# zero

*Type Property*

A value that represents time zero.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
static let zero: CMTime
```

## Discussion

Don’t test a time against this constant using (time == [`zero`](zero.md)) because there are many times that are also `0`. Use [`CMTimeCompare(_:_:)`](../cmtimecompare(____)~5d9fa5.md) instead.

## See Also

### Constants

- [`invalid`](invalid.md) — A value that represents an invalid time.
- [`indefinite`](indefinite.md) — A value that represents an indefinite time.
- [`negativeInfinity`](negativeinfinity.md) — A value that represents negative infinity.
- [`positiveInfinity`](positiveinfinity.md) — A value that represents positive infinity.
