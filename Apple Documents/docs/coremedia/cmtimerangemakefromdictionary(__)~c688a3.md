---
title: "CMTimeRangeMakeFromDictionary(_:)"
path: /documentation/coremedia/cmtimerangemakefromdictionary(_:)
url: https://developer.apple.com/documentation/coremedia/cmtimerangemakefromdictionary(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeRangeMakeFromDictionary(_:)

*Function*

Creates a time range from a dictionary representation of its fields.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeRangeMakeFromDictionary(_ dictionaryRepresentation: CFDictionary) -> CMTimeRange
```

## Parameters

- `dictionaryRepresentation`: A dictionary from which to create the time range.

## Return Value

A valid time range structure, or an invalid time range if `dict` doesn’t have the necessary values.

## Discussion

This is useful when getting Core Media time ranges from Core Foundation container types. For keys in the dictionary, see [Dictionary Keys](cmtimerange-dictionary-keys.md).

## See Also

### Creating Time Ranges

- [`CMTimeRangeMake(start:duration:)`](cmtimerangemake(start_duration_)~833c57.md) — Creates a valid time range with a start time and duration.
- [`CMTimeRangeFromTimeToTime(start:end:)`](cmtimerangefromtimetotime(start_end_)~93bcf4.md) — Creates a valid time range from a start and end time.
