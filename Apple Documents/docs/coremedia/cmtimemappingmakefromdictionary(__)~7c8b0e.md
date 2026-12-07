---
title: "CMTimeMappingMakeFromDictionary(_:)"
path: /documentation/coremedia/cmtimemappingmakefromdictionary(_:)
url: https://developer.apple.com/documentation/coremedia/cmtimemappingmakefromdictionary(_:)
kind: func
module: Core Media
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeMappingMakeFromDictionary(_:)

*Function*

Creates a time mapping from a dictionary representation.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeMappingMakeFromDictionary(_ dictionaryRepresentation: CFDictionary) -> CMTimeMapping
```

## Parameters

- `dictionaryRepresentation`: A dictionary representation of a time mapping that you previously created by calling the [`CMTimeMappingCopyAsDictionary(_:allocator:)`](cmtimemappingcopyasdictionary(__allocator_)~d3c56f.md) function.

## Return Value

A new time mapping.

## Discussion

If the dictionary you provide doesn’t have the requisite keyed values, the system returns an invalid time mapping.

## See Also

### Creating Time Mappings

- [`CMTimeMappingMake(source:target:)`](cmtimemappingmake(source_target_)~a001b8.md) — Creates a time mapping with a source and target time range.
- [`CMTimeMappingMakeEmpty(target:)`](cmtimemappingmakeempty(target_)~943479.md) — Creates a valid time mapping with an empty source.
