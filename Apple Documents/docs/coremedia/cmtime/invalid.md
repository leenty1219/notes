---
title: "invalid"
path: /documentation/coremedia/cmtime/invalid
url: https://developer.apple.com/documentation/coremedia/cmtime/invalid
kind: property
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# invalid

*Type Property*

A value that represents an invalid time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
static let invalid: CMTime
```

## Discussion

An invalid time has all of its fields set to `0`.

Don’t test a time against this constant using (time == [`invalid`](invalid.md)) because there are many times that are also invalid. Use [`CMTIME_IS_INVALID(_:)`](../cmtime_is_invalid(__)~449df4.md) instead.

## See Also

### Constants

- [`zero`](zero.md) — A value that represents time zero.
- [`indefinite`](indefinite.md) — A value that represents an indefinite time.
- [`negativeInfinity`](negativeinfinity.md) — A value that represents negative infinity.
- [`positiveInfinity`](positiveinfinity.md) — A value that represents positive infinity.
