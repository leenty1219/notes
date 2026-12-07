---
title: "CMTimebaseCreateWithSourceTimebase(allocator:sourceTimebase:timebaseOut:)"
path: /documentation/coremedia/cmtimebasecreatewithsourcetimebase(allocator:sourcetimebase:timebaseout:)
url: https://developer.apple.com/documentation/coremedia/cmtimebasecreatewithsourcetimebase(allocator:sourcetimebase:timebaseout:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimebaseCreateWithSourceTimebase(allocator:sourceTimebase:timebaseOut:)

*Function*

Creates a timebase by using a source timebase.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimebaseCreateWithSourceTimebase(allocator: CFAllocator?, sourceTimebase: CMTimebase, timebaseOut: UnsafeMutablePointer<CMTimebase?>) -> OSStatus
```

## Parameters

- `allocator`: The allocator to use for creating the timebase.
- `sourceTimebase`: The source timebase.
- `timebaseOut`: Receives the timebase the function creates.

## See Also

### Creating Timebases

- [`CMTimebaseCreateWithSourceClock(allocator:sourceClock:timebaseOut:)`](cmtimebasecreatewithsourceclock(allocator_sourceclock_timebaseout_)~7bfda6.md) — Creates a timebase by using a source clock.
