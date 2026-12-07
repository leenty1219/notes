---
title: "CMTimeMappingMakeEmpty(target:)"
path: /documentation/coremedia/cmtimemappingmakeempty(target:)
url: https://developer.apple.com/documentation/coremedia/cmtimemappingmakeempty(target:)
kind: func
module: Core Media
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeMappingMakeEmpty(target:)

*Function*

Creates a valid time mapping with an empty source.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeMappingMakeEmpty(target: CMTimeRange) -> CMTimeMapping
```

## Parameters

- `target`: A time range on the target timeline.

## Return Value

A new time mapping.

## Discussion

The target time range must have a duration whose epoch is `0`, otherwise the system returns an invalid time mapping.

## See Also

### Creating Time Mappings

- [`CMTimeMappingMake(source:target:)`](cmtimemappingmake(source_target_)~a001b8.md) — Creates a time mapping with a source and target time range.
- [`CMTimeMappingMakeFromDictionary(_:)`](cmtimemappingmakefromdictionary(__)~7c8b0e.md) — Creates a time mapping from a dictionary representation.
