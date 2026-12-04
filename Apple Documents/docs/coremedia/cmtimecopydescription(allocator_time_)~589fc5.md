---
title: "CMTimeCopyDescription(allocator:time:)"
path: /documentation/coremedia/cmtimecopydescription(allocator:time:)
url: https://developer.apple.com/documentation/coremedia/cmtimecopydescription(allocator:time:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeCopyDescription(allocator:time:)

*Function*

Creates a string representation of the time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeCopyDescription(allocator: CFAllocator?, time: CMTime) -> CFString?
```

## Parameters

- `allocator`: An allocator with which to create the description. Pass [`kCFAllocatorDefault`](../corefoundation/kcfallocatordefault.md) to use the default allocator.
- `time`: The time to describe.

## Return Value

A string representation of the time.

## See Also

### Representing Times

- [`CMTimeShow(_:)`](cmtimeshow(__)~c4d2e7.md) — Prints a description of the time to the console.
- [`CMTimeCopyAsDictionary(_:allocator:)`](cmtimecopyasdictionary(__allocator_)~b9ce1c.md) — Creates a dictionary representation of the time.
