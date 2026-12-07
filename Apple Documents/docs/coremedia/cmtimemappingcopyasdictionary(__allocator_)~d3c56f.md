---
title: "CMTimeMappingCopyAsDictionary(_:allocator:)"
path: /documentation/coremedia/cmtimemappingcopyasdictionary(_:allocator:)
url: https://developer.apple.com/documentation/coremedia/cmtimemappingcopyasdictionary(_:allocator:)
kind: func
module: Core Media
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeMappingCopyAsDictionary(_:allocator:)

*Function*

Returns a dictionary representation of a time mapping.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeMappingCopyAsDictionary(_ mapping: CMTimeMapping, allocator: CFAllocator?) -> CFDictionary?
```

## Parameters

- `mapping`: The time mapping for which to create a dictionary representation.
- `allocator`: An allocator to use to create a dictionary. Pass `kCFAllocatorDefault` to use the default allocator.

## Return Value

A dictionary representation of a time mapping.

## See Also

### Representing Time Mappings

- [`CMTimeMappingCopyDescription(allocator:mapping:)`](cmtimemappingcopydescription(allocator_mapping_)~731818.md) — Copies a string description of a time mapping.
- [`CMTimeMappingShow(_:)`](cmtimemappingshow(__)~c8311c.md) — Prints a description of a time mapping to standard output.
