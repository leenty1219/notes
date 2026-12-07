---
title: "CMTimebaseCreateWithSourceClock(allocator:sourceClock:timebaseOut:)"
path: /documentation/coremedia/cmtimebasecreatewithsourceclock(allocator:sourceclock:timebaseout:)
url: https://developer.apple.com/documentation/coremedia/cmtimebasecreatewithsourceclock(allocator:sourceclock:timebaseout:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimebaseCreateWithSourceClock(allocator:sourceClock:timebaseOut:)

*Function*

Creates a timebase by using a source clock.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimebaseCreateWithSourceClock(allocator: CFAllocator?, sourceClock: CMClock, timebaseOut: UnsafeMutablePointer<CMTimebase?>) -> OSStatus
```

## Parameters

- `allocator`: The allocator to use for creating the timebase.
- `sourceClock`: The source clock.
- `timebaseOut`: Receives the timebase the function creates.

## See Also

### Creating Timebases

- [`CMTimebaseCreateWithSourceTimebase(allocator:sourceTimebase:timebaseOut:)`](cmtimebasecreatewithsourcetimebase(allocator_sourcetimebase_timebaseout_)~e6ad53.md) — Creates a timebase by using a source timebase.
