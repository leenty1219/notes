---
title: "CMTimeRangeMake(start:duration:)"
path: /documentation/coremedia/cmtimerangemake(start:duration:)
url: https://developer.apple.com/documentation/coremedia/cmtimerangemake(start:duration:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeRangeMake(start:duration:)

*Function*

Creates a valid time range with a start time and duration.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeRangeMake(start: CMTime, duration: CMTime) -> CMTimeRange
```

## Parameters

- `start`: The start of the time range.
- `duration`: The duration of the time range.

## Return Value

A valid time range structure, or an invalid time range if the duration’s epoch isn’t `0`.

## See Also

### Creating Time Ranges

- [`CMTimeRangeMakeFromDictionary(_:)`](cmtimerangemakefromdictionary(__)~c688a3.md) — Creates a time range from a dictionary representation of its fields.
- [`CMTimeRangeFromTimeToTime(start:end:)`](cmtimerangefromtimetotime(start_end_)~93bcf4.md) — Creates a valid time range from a start and end time.
