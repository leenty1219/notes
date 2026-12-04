---
title: "CMTimeMaximum(_:_:)"
path: /documentation/coremedia/cmtimemaximum(_:_:)
url: https://developer.apple.com/documentation/coremedia/cmtimemaximum(_:_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeMaximum(_:_:)

*Function*

Returns the greater of two time values.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeMaximum(_ time1: CMTime, _ time2: CMTime) -> CMTime
```

## Parameters

- `time1`: A time value.
- `time2`: Another time value.

## Return Value

The greater of the two times.

## See Also

### Comparing Times

- [`CMTimeCompare(_:_:)`](cmtimecompare(____)~5d9fa5.md) — Returns the numerical relationship of two times.
- [`CMTimeMinimum(_:_:)`](cmtimeminimum(____)~15c999.md) — Returns the lesser of two time values.
