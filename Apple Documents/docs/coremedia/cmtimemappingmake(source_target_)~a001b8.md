---
title: "CMTimeMappingMake(source:target:)"
path: /documentation/coremedia/cmtimemappingmake(source:target:)
url: https://developer.apple.com/documentation/coremedia/cmtimemappingmake(source:target:)
kind: func
module: Core Media
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeMappingMake(source:target:)

*Function*

Creates a time mapping with a source and target time range.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeMappingMake(source: CMTimeRange, target: CMTimeRange) -> CMTimeMapping
```

## Parameters

- `source`: A time range on the source timeline.
- `target`: A time range on the target timeline.

## Return Value

A new time mapping.

## Discussion

The source and target parameters must have durations whose epoch is `0`, otherwise the system returns an invalid time mapping.

## See Also

### Creating Time Mappings

- [`CMTimeMappingMakeEmpty(target:)`](cmtimemappingmakeempty(target_)~943479.md) — Creates a valid time mapping with an empty source.
- [`CMTimeMappingMakeFromDictionary(_:)`](cmtimemappingmakefromdictionary(__)~7c8b0e.md) — Creates a time mapping from a dictionary representation.
