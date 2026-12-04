---
title: "CMTimeMapping"
path: /documentation/coremedia/cmtimemapping-api
url: https://developer.apple.com/documentation/coremedia/cmtimemapping-api
kind: collectionGroup
module: Core Media
---

# CMTimeMapping

*API Collection*

A structure that maps a segment of a source time range to a target time range.

## Topics

### Creating Time Mappings

- [`CMTimeMappingMake(source:target:)`](cmtimemappingmake(source_target_)~a001b8.md) — Creates a time mapping with a source and target time range.
- [`CMTimeMappingMakeEmpty(target:)`](cmtimemappingmakeempty(target_)~943479.md) — Creates a valid time mapping with an empty source.
- [`CMTimeMappingMakeFromDictionary(_:)`](cmtimemappingmakefromdictionary(__)~7c8b0e.md) — Creates a time mapping from a dictionary representation.

### Representing Time Mappings

- [`CMTimeMappingCopyAsDictionary(_:allocator:)`](cmtimemappingcopyasdictionary(__allocator_)~d3c56f.md) — Returns a dictionary representation of a time mapping.
- [`CMTimeMappingCopyDescription(allocator:mapping:)`](cmtimemappingcopydescription(allocator_mapping_)~731818.md) — Copies a string description of a time mapping.
- [`CMTimeMappingShow(_:)`](cmtimemappingshow(__)~c8311c.md) — Prints a description of a time mapping to standard output.

### Data Types

- [`CMTimeMapping`](cmtimemapping.md) — A structure that maps a segment of a source time range to a target time range.

### Constants

- [`invalid`](cmtimemapping/invalid.md) — An invalid time mapping.
- [`kCMTimeMappingSourceKey`](kcmtimemappingsourcekey.md) — A dictionary key for a source time range.
- [`kCMTimeMappingTargetKey`](kcmtimemappingtargetkey.md) — A dictionary key for a target time range.

## See Also

### Time Representation

- [CMTime](cmtime-api.md) — A structure that represents time.
- [CMTimeRange](cmtimerange-api.md) — A structure that represents a range of time.
