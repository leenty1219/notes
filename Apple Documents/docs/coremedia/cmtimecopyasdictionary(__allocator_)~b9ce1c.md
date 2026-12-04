---
title: "CMTimeCopyAsDictionary(_:allocator:)"
path: /documentation/coremedia/cmtimecopyasdictionary(_:allocator:)
url: https://developer.apple.com/documentation/coremedia/cmtimecopyasdictionary(_:allocator:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeCopyAsDictionary(_:allocator:)

*Function*

Creates a dictionary representation of the time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeCopyAsDictionary(_ time: CMTime, allocator: CFAllocator?) -> CFDictionary?
```

## Parameters

- `time`: A time from which to create a dictionary.
- `allocator`: An allocator with which to create the dictionary. Pass [`kCFAllocatorDefault`](../corefoundation/kcfallocatordefault.md) to use the default allocator.

## Return Value

A dictionary representation of the time.

## See Also

### Representing Times

- [`CMTimeShow(_:)`](cmtimeshow(__)~c4d2e7.md) — Prints a description of the time to the console.
- [`CMTimeCopyDescription(allocator:time:)`](cmtimecopydescription(allocator_time_)~589fc5.md) — Creates a string representation of the time.
