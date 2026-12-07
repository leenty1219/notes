---
title: "indefinite"
path: /documentation/coremedia/cmtime/indefinite
url: https://developer.apple.com/documentation/coremedia/cmtime/indefinite
kind: property
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# indefinite

*Type Property*

A value that represents an indefinite time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
static let indefinite: CMTime
```

## Discussion

Don’t test a time against this constant using (`time ==` [`indefinite`](indefinite.md)) because there are many that are also indefinite. Use [`CMTIME_IS_INDEFINITE(_:)`](../cmtime_is_indefinite(__)~98a315.md) instead.

## See Also

### Constants

- [`zero`](zero.md) — A value that represents time zero.
- [`invalid`](invalid.md) — A value that represents an invalid time.
- [`negativeInfinity`](negativeinfinity.md) — A value that represents negative infinity.
- [`positiveInfinity`](positiveinfinity.md) — A value that represents positive infinity.
