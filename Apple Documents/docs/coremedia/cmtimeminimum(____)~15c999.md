---
title: "CMTimeMinimum(_:_:)"
path: /documentation/coremedia/cmtimeminimum(_:_:)
url: https://developer.apple.com/documentation/coremedia/cmtimeminimum(_:_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeMinimum(_:_:)

*Function*

Returns the lesser of two time values.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeMinimum(_ time1: CMTime, _ time2: CMTime) -> CMTime
```

## Parameters

- `time1`: A time value.
- `time2`: Another time value.

## Return Value

The lesser of the two times.

## See Also

### Comparing Times

- [`CMTimeCompare(_:_:)`](cmtimecompare(____)~5d9fa5.md) — Returns the numerical relationship of two times.
- [`CMTimeMaximum(_:_:)`](cmtimemaximum(____)~0a3a23.md) — Returns the greater of two time values.
