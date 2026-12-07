---
title: "CMTimeMappingShow(_:)"
path: /documentation/coremedia/cmtimemappingshow(_:)
url: https://developer.apple.com/documentation/coremedia/cmtimemappingshow(_:)
kind: func
module: Core Media
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeMappingShow(_:)

*Function*

Prints a description of a time mapping to standard output.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeMappingShow(_ mapping: CMTimeMapping)
```

## Parameters

- `mapping`: The time mapping to show.

## Discussion

You typically use this function for debugging purposes.

## See Also

### Representing Time Mappings

- [`CMTimeMappingCopyAsDictionary(_:allocator:)`](cmtimemappingcopyasdictionary(__allocator_)~d3c56f.md) — Returns a dictionary representation of a time mapping.
- [`CMTimeMappingCopyDescription(allocator:mapping:)`](cmtimemappingcopydescription(allocator_mapping_)~731818.md) — Copies a string description of a time mapping.
