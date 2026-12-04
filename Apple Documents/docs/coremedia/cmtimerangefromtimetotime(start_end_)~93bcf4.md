---
title: "CMTimeRangeFromTimeToTime(start:end:)"
path: /documentation/coremedia/cmtimerangefromtimetotime(start:end:)
url: https://developer.apple.com/documentation/coremedia/cmtimerangefromtimetotime(start:end:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeRangeFromTimeToTime(start:end:)

*Function*

Creates a valid time range from a start and end time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeRangeFromTimeToTime(start: CMTime, end: CMTime) -> CMTimeRange
```

## Parameters

- `start`: The start time of the range.
- `end`: The end time of the range.

## Return Value

A valid time range structure.

## See Also

### Creating Time Ranges

- [`CMTimeRangeMake(start:duration:)`](cmtimerangemake(start_duration_)~833c57.md) — Creates a valid time range with a start time and duration.
- [`CMTimeRangeMakeFromDictionary(_:)`](cmtimerangemakefromdictionary(__)~c688a3.md) — Creates a time range from a dictionary representation of its fields.
