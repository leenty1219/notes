---
title: "CMTimeShow(_:)"
path: /documentation/coremedia/cmtimeshow(_:)
url: https://developer.apple.com/documentation/coremedia/cmtimeshow(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeShow(_:)

*Function*

Prints a description of the time to the console.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeShow(_ time: CMTime)
```

## Parameters

- `time`: A time to show.

## Discussion

This function is most appropriate to use for debugging purposes.

## See Also

### Representing Times

- [`CMTimeCopyDescription(allocator:time:)`](cmtimecopydescription(allocator_time_)~589fc5.md) — Creates a string representation of the time.
- [`CMTimeCopyAsDictionary(_:allocator:)`](cmtimecopyasdictionary(__allocator_)~b9ce1c.md) — Creates a dictionary representation of the time.
