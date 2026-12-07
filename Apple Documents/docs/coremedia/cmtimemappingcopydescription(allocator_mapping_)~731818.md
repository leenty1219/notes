---
title: "CMTimeMappingCopyDescription(allocator:mapping:)"
path: /documentation/coremedia/cmtimemappingcopydescription(allocator:mapping:)
url: https://developer.apple.com/documentation/coremedia/cmtimemappingcopydescription(allocator:mapping:)
kind: func
module: Core Media
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeMappingCopyDescription(allocator:mapping:)

*Function*

Copies a string description of a time mapping.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeMappingCopyDescription(allocator: CFAllocator?, mapping: CMTimeMapping) -> CFString?
```

## Parameters

- `allocator`: An allocator to use to create a dictionary. Pass `kCFAllocatorDefault` to use the default allocator.
- `mapping`: The time mapping from which to copy a description.

## Return Value

A string description of a time mapping.

## See Also

### Representing Time Mappings

- [`CMTimeMappingCopyAsDictionary(_:allocator:)`](cmtimemappingcopyasdictionary(__allocator_)~d3c56f.md) — Returns a dictionary representation of a time mapping.
- [`CMTimeMappingShow(_:)`](cmtimemappingshow(__)~c8311c.md) — Prints a description of a time mapping to standard output.
